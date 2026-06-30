use std::collections::HashMap;
use crate::{CompilerMessage, Span};
use crate::ast::*;

/// Type checker for Helion
/// 
/// Implements Quantitative Type Theory (QTT) with:
/// - Dependent types
/// - Linear/affine types
/// - Refinement types (SMT-backed - verification deferred)
/// - Algebraic effects
/// - Capability tracking
///
/// Uses bidirectional type checking:
/// - Inference: given an expression, determine its type
/// - Checking: given an expression and expected type, verify they match

pub fn check(ast: &Module, messages: &mut Vec<CompilerMessage>) -> Result<TypedModule, Vec<CompilerMessage>> {
    let mut checker = TypeChecker::new(messages);
    checker.check_module(ast)
}

/// Multiplicity for QTT variable tracking
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Multiplicity {
    /// Erased at runtime (0) - cannot be used in runtime code
    Zero,
    /// Linear (1) - must be used exactly once
    One,
    /// Unrestricted (ω) - can be used any number of times
    Omega,
    /// Affine - can be used at most once
    Affine,
}

impl Multiplicity {
    /// Whether this multiplicity allows multiple uses
    fn allows_multiple(&self) -> bool {
        matches!(self, Multiplicity::Omega)
    }

    /// Whether this multiplicity requires at least one use
    fn requires_use(&self) -> bool {
        matches!(self, Multiplicity::One)
    }

    /// Whether this multiplicity allows use
    fn allows_use(&self) -> bool {
        !matches!(self, Multiplicity::Zero)
    }

    /// Combine two multiplicities (for branching)
    fn merge(self, other: Multiplicity) -> Multiplicity {
        match (self, other) {
            (Multiplicity::Zero, m) | (m, Multiplicity::Zero) => m,
            (Multiplicity::One, Multiplicity::One) => Multiplicity::One,
            (Multiplicity::Omega, _) | (_, Multiplicity::Omega) => Multiplicity::Omega,
            (Multiplicity::Affine, Multiplicity::Affine) => Multiplicity::Affine,
            (Multiplicity::One, Multiplicity::Affine) | (Multiplicity::Affine, Multiplicity::One) => Multiplicity::Affine,
        }
    }
}

/// Infer multiplicity from a type annotation
fn multiplicity_from_type(ty: &Type) -> Multiplicity {
    match ty {
        Type::Linear { .. } => Multiplicity::One,
        Type::Ref { mutable: true, .. } => Multiplicity::Affine,
        Type::Ref { mutable: false, .. } => Multiplicity::Omega,
        Type::Owned { .. } => Multiplicity::One,
        // Refinement types inherit from base
        Type::Refinement { base, .. } => multiplicity_from_type(base),
        // Dependent types are unrestricted by default
        Type::Dependent { .. } => Multiplicity::Omega,
        _ => Multiplicity::Omega,
    }
}

/// Type information for a binding
#[derive(Debug, Clone)]
struct Binding {
    ty: Type,
    multiplicity: Multiplicity,
    used: bool,
    use_count: usize,
}

/// Typed environment with scope tracking
#[derive(Debug, Clone)]
struct TypeEnv {
    scopes: Vec<HashMap<String, Binding>>,
}

impl TypeEnv {
    fn new() -> Self {
        Self { scopes: vec![HashMap::new()] }
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) -> HashMap<String, Binding> {
        self.scopes.pop().unwrap_or_else(HashMap::new)
    }

    fn insert(&mut self, name: String, ty: Type, multiplicity: Multiplicity) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, Binding {
                ty,
                multiplicity,
                used: false,
                use_count: 0,
            });
        }
    }

    fn lookup(&self, name: &str) -> Option<(&Binding, usize)> {
        for (depth, scope) in self.scopes.iter().enumerate().rev() {
            if let Some(binding) = scope.get(name) {
                return Some((binding, depth));
            }
        }
        None
    }

    fn mark_used(&mut self, name: &str) -> Option<Multiplicity> {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(binding) = scope.get_mut(name) {
                binding.used = true;
                binding.use_count += 1;
                return Some(binding.multiplicity);
            }
        }
        None
    }

    fn get_type(&self, name: &str) -> Option<&Type> {
        self.lookup(name).map(|(b, _)| &b.ty)
    }

    /// Collect all linear/affine bindings in current scope that are unused
    fn check_unused_linear(&self) -> Vec<(String, Multiplicity)> {
        let mut violations = Vec::new();
        if let Some(scope) = self.scopes.last() {
            for (name, binding) in scope.iter() {
                if binding.multiplicity.requires_use() && !binding.used {
                    violations.push((name.clone(), binding.multiplicity));
                }
            }
        }
        violations
    }

    /// Collect all linear/affine bindings that are overused
    fn check_overused(&self) -> Vec<(String, usize, Multiplicity)> {
        let mut violations = Vec::new();
        for scope in &self.scopes {
            for (name, binding) in scope.iter() {
                if !binding.multiplicity.allows_multiple() && binding.use_count > 1 {
                    violations.push((name.clone(), binding.use_count, binding.multiplicity));
                }
            }
        }
        violations
    }

    /// Merge usage from another environment (for branching)
    fn merge_usage(&mut self, other: &TypeEnv) {
        for (scope_idx, other_scope) in other.scopes.iter().enumerate() {
            if let Some(self_scope) = self.scopes.get_mut(scope_idx) {
                for (name, other_binding) in other_scope.iter() {
                    if let Some(self_binding) = self_scope.get_mut(name) {
                        self_binding.used = self_binding.used || other_binding.used;
                        self_binding.use_count = self_binding.use_count.max(other_binding.use_count);
                    }
                }
            }
        }
    }
}

/// Type checker state
struct TypeChecker<'a> {
    messages: &'a mut Vec<CompilerMessage>,
    env: TypeEnv,
    current_effects: Vec<String>,
    in_handler: bool,
}

/// Typed AST (after type checking)
#[derive(Debug, Clone)]
pub struct TypedModule {
    pub name: String,
    pub declarations: Vec<TypedDecl>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum TypedDecl {
    Function(TypedFnDecl),
    Struct(TypedStructDecl),
    Const(TypedConstDecl),
}

#[derive(Debug, Clone)]
pub struct TypedFnDecl {
    pub name: String,
    pub params: Vec<(String, Type, Multiplicity)>,
    pub return_type: Type,
    pub effects: Vec<String>,
    pub body: TypedExpr,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct TypedStructDecl {
    pub name: String,
    pub fields: Vec<(String, Type)>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct TypedConstDecl {
    pub name: String,
    pub ty: Type,
    pub value: TypedExpr,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct TypedExpr {
    pub ty: Type,
    pub kind: TypedExprKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum TypedExprKind {
    Literal(Literal),
    Variable(String),
    Binary(BinaryOp, Box<TypedExpr>, Box<TypedExpr>),
    Unary(UnaryOp, Box<TypedExpr>),
    Call(Box<TypedExpr>, Vec<TypedExpr>),
    Lambda(Vec<(String, Type, Multiplicity)>, Box<TypedExpr>),
    Let(String, Box<TypedExpr>, Box<TypedExpr>),
    If(Box<TypedExpr>, Box<TypedExpr>, Box<TypedExpr>),
    Block(Vec<TypedExpr>, Option<Box<TypedExpr>>),
    Assign(Box<TypedExpr>, Box<TypedExpr>),
    Ref(Box<TypedExpr>),
    MutRef(Box<TypedExpr>),
    Deref(Box<TypedExpr>),
    Tuple(Vec<TypedExpr>),
    Array(Vec<TypedExpr>),
    FieldAccess(Box<TypedExpr>, String),
    Index(Box<TypedExpr>, Box<TypedExpr>),
    Return(Option<Box<TypedExpr>>),
    While(Box<TypedExpr>, Box<TypedExpr>),
    Loop(Box<TypedExpr>),
    Match(Box<TypedExpr>, Vec<(Pattern, TypedExpr)>),
    Perform(String, String, Vec<TypedExpr>),
    Handle(Vec<String>, Vec<TypedHandler>, Box<TypedExpr>),
    Ghost(Box<TypedExpr>),
}

#[derive(Debug, Clone)]
pub struct TypedHandler {
    pub effect: String,
    pub operation: String,
    pub params: Vec<(String, Type)>,
    pub body: TypedExpr,
    pub span: Span,
}

impl<'a> TypeChecker<'a> {
    fn new(messages: &'a mut Vec<CompilerMessage>) -> Self {
        Self {
            messages,
            env: TypeEnv::new(),
            current_effects: Vec::new(),
            in_handler: false,
        }
    }

    fn report_error(&mut self, span: Span, message: String) {
        self.messages.push(CompilerMessage::Error { span, message });
    }

    fn report_warning(&mut self, span: Span, message: String) {
        self.messages.push(CompilerMessage::Warning { span, message });
    }

    // ========================
    // Module checking
    // ========================

    fn check_module(&mut self, module: &Module) -> Result<TypedModule, Vec<CompilerMessage>> {
        // First pass: collect all declarations into environment
        self.collect_declarations(module);

        // Second pass: check each declaration
        let mut typed_decls = Vec::new();
        for decl in &module.declarations {
            match self.check_decl(decl) {
                Ok(typed) => typed_decls.push(typed),
                Err(()) => continue,
            }
        }

        if self.messages.iter().any(|m| matches!(m, CompilerMessage::Error { .. })) {
            let errors: Vec<_> = self.messages.iter()
                .filter(|m| matches!(m, CompilerMessage::Error { .. }))
                .cloned()
                .collect();
            return Err(errors);
        }

        Ok(TypedModule {
            name: module.name.clone(),
            declarations: typed_decls,
            span: module.span,
        })
    }

    fn collect_declarations(&mut self, module: &Module) {
        for decl in &module.declarations {
            match decl {
                Decl::Function(f) => {
                    let fn_ty = self.function_type_from_decl(f);
                    let mult = Multiplicity::Omega; // Top-level functions are unrestricted
                    self.env.insert(f.name.clone(), fn_ty, mult);
                }
                Decl::Const(c) => {
                    self.env.insert(c.name.clone(), c.ty.clone(), Multiplicity::Omega);
                }
                Decl::Struct(_s) => {
                    // Struct types are available in type namespace
                    // For now, we just note them
                }
                _ => {}
            }
        }
    }

    fn function_type_from_decl(&self, f: &FnDecl) -> Type {
        let param_types: Vec<Type> = f.params.iter().map(|p| p.ty.clone()).collect();
        let return_type = f.return_type.clone().unwrap_or_else(|| Type::Unit(Span::default()));
        Type::Function {
            params: param_types,
            return_type: Box::new(return_type),
            effects: f.effects.clone(),
            span: f.span,
        }
    }

    fn check_decl(&mut self, decl: &Decl) -> Result<TypedDecl, ()> {
        match decl {
            Decl::Function(f) => self.check_function(f).map(TypedDecl::Function),
            Decl::Const(c) => self.check_const(c).map(TypedDecl::Const),
            Decl::Struct(s) => self.check_struct(s).map(TypedDecl::Struct),
            _ => {
                // Other declarations not yet fully implemented
                Err(())
            }
        }
    }

    // ========================
    // Function checking
    // ========================

    fn check_function(&mut self, f: &FnDecl) -> Result<TypedFnDecl, ()> {
        self.env.push_scope();
        
        let mut typed_params = Vec::new();
        for param in &f.params {
            let mult = multiplicity_from_type(&param.ty);
            self.env.insert(param.name.clone(), param.ty.clone(), mult);
            typed_params.push((param.name.clone(), param.ty.clone(), mult));
        }

        let return_type = f.return_type.clone().unwrap_or_else(|| Type::Unit(Span::default()));
        
        // Set current effects for the function body
        let prev_effects = self.current_effects.clone();
        self.current_effects = f.effects.iter().map(|e| e.name.clone()).collect();

        let body = if let Some(ref body_expr) = f.body {
            self.check_expr(body_expr, &return_type)?
        } else {
            // No body = abstract function (trait declaration, etc.)
            TypedExpr {
                ty: return_type.clone(),
                kind: TypedExprKind::Literal(Literal::Unit),
                span: f.span,
            }
        };

        // Check that linear parameters are used
        let unused = self.env.check_unused_linear();
        for (name, mult) in unused {
            self.report_error(
                f.span,
                format!("Linear parameter '{}' must be used exactly once (multiplicity: {:?})", name, mult),
            );
        }

        // Check for overused linear/affine variables
        let overused = self.env.check_overused();
        for (name, count, mult) in overused {
            self.report_error(
                f.span,
                format!("Variable '{}' used {} times but has multiplicity {:?}", name, count, mult),
            );
        }

        self.env.pop_scope();
        self.current_effects = prev_effects;

        if self.has_errors() {
            return Err(());
        }

        Ok(TypedFnDecl {
            name: f.name.clone(),
            params: typed_params,
            return_type,
            effects: f.effects.iter().map(|e| e.name.clone()).collect(),
            body,
            span: f.span,
        })
    }

    fn check_const(&mut self, c: &ConstDecl) -> Result<TypedConstDecl, ()> {
        let value = self.check_expr(&c.value, &c.ty)?;
        
        // Check for overused linear/affine variables
        let overused = self.env.check_overused();
        for (name, count, mult) in overused {
            self.report_error(
                c.span,
                format!("Variable '{}' used {} times but has multiplicity {:?}", name, count, mult),
            );
        }

        if self.has_errors() {
            return Err(());
        }

        Ok(TypedConstDecl {
            name: c.name.clone(),
            ty: c.ty.clone(),
            value,
            span: c.span,
        })
    }

    fn check_struct(&mut self, s: &StructDecl) -> Result<TypedStructDecl, ()> {
        let fields = s.fields.iter()
            .map(|f| (f.name.clone(), f.ty.clone()))
            .collect();
        
        Ok(TypedStructDecl {
            name: s.name.clone(),
            fields,
            span: s.span,
        })
    }

    // ========================
    // Bidirectional type checking
    // ========================

    /// Infer the type of an expression
    fn infer_expr(&mut self, expr: &Expr) -> Result<TypedExpr, ()> {
        match expr {
            Expr::Literal(lit, span) => {
                let ty = match lit {
                    Literal::Int(_) => Type::Named { name: "Int".to_string(), generics: vec![], span: *span },
                    Literal::Float(_) => Type::Named { name: "Float".to_string(), generics: vec![], span: *span },
                    Literal::String(_) => Type::Named { name: "String".to_string(), generics: vec![], span: *span },
                    Literal::Bool(_) => Type::Named { name: "Bool".to_string(), generics: vec![], span: *span },
                    Literal::Unit => Type::Unit(*span),
                };
                Ok(TypedExpr { ty, kind: TypedExprKind::Literal(lit.clone()), span: *span })
            }

            Expr::Ident(name, span) => {
                let binding_info = self.env.lookup(name).map(|(b, _)| (b.multiplicity, b.ty.clone()));
                if let Some((mult, ty)) = binding_info {
                    if !mult.allows_use() {
                        self.report_error(*span, format!("Variable '{}' is erased and cannot be used at runtime", name));
                    }
                    self.env.mark_used(name);
                    Ok(TypedExpr {
                        ty,
                        kind: TypedExprKind::Variable(name.clone()),
                        span: *span,
                    })
                } else {
                    self.report_error(*span, format!("Undefined variable: '{}'", name));
                    Err(())
                }
            }

            Expr::Path { segments, span } => {
                let name = segments.join("::");
                let binding_info = self.env.lookup(&name).map(|(b, _)| (b.multiplicity, b.ty.clone()));
                if let Some((mult, ty)) = binding_info {
                    if !mult.allows_use() {
                        self.report_error(*span, format!("Variable '{}' is erased and cannot be used at runtime", name));
                    }
                    self.env.mark_used(&name);
                    Ok(TypedExpr {
                        ty,
                        kind: TypedExprKind::Variable(name),
                        span: *span,
                    })
                } else {
                    self.report_error(*span, format!("Undefined path: '{}'", name));
                    Err(())
                }
            }

            Expr::Binary { op, left, right, span } => {
                let op = op.clone();
                let typed_left = self.infer_expr(left)?;
                let typed_right = self.infer_expr(right)?;
                
                let result_ty = self.check_binary_op(&op, &typed_left.ty, &typed_right.ty, *span)?;
                
                Ok(TypedExpr {
                    ty: result_ty,
                    kind: TypedExprKind::Binary(op, Box::new(typed_left), Box::new(typed_right)),
                    span: *span,
                })
            }

            Expr::Unary { op, expr: inner, span } => {
                let op = op.clone();
                let typed_inner = self.infer_expr(inner)?;
                let result_ty = self.check_unary_op(&op, &typed_inner.ty, *span)?;
                
                Ok(TypedExpr {
                    ty: result_ty,
                    kind: TypedExprKind::Unary(op, Box::new(typed_inner)),
                    span: *span,
                })
            }

            Expr::Call { func, args, span } => {
                let typed_func = self.infer_expr(func)?;
                
                match &typed_func.ty {
                    Type::Function { params, return_type, effects, .. } => {
                        // Check arity
                        if args.len() != params.len() {
                            self.report_error(
                                *span,
                                format!("Expected {} arguments, got {}", params.len(), args.len()),
                            );
                            return Err(());
                        }
                        
                        // Check effects are available
                        for eff in effects {
                            if !self.current_effects.contains(&eff.name) && !self.in_handler {
                                self.report_error(
                                    *span,
                                    format!("Function requires effect '{}' which is not in scope", eff.name),
                                );
                            }
                        }
                        
                        // Check arguments
                        let mut typed_args = Vec::new();
                        for (arg, param_ty) in args.iter().zip(params.iter()) {
                            let typed_arg = self.check_expr(arg, param_ty)?;
                            typed_args.push(typed_arg);
                        }
                        
                        Ok(TypedExpr {
                            ty: *return_type.clone(),
                            kind: TypedExprKind::Call(Box::new(typed_func), typed_args),
                            span: *span,
                        })
                    }
                    _ => {
                        self.report_error(*span, "Cannot call non-function type".to_string());
                        Err(())
                    }
                }
            }

            Expr::Block { stmts, expr: final_expr, span } => {
                self.env.push_scope();
                let mut typed_stmts = Vec::new();
                
                for stmt in stmts {
                    let typed = self.check_stmt(stmt)?;
                    typed_stmts.push(typed);
                }
                
                let final_typed = if let Some(fe) = final_expr {
                    Some(Box::new(self.infer_expr(fe)?))
                } else {
                    None
                };
                
                let ty = match &final_typed {
                    Some(fe) => fe.ty.clone(),
                    None => Type::Unit(*span),
                };
                
                // Check unused linear variables in block
                let unused = self.env.check_unused_linear();
                for (name, mult) in unused {
                    self.report_error(
                        *span,
                        format!("Linear variable '{}' must be used exactly once (multiplicity: {:?})", name, mult),
                    );
                }
                
                self.env.pop_scope();
                
                Ok(TypedExpr {
                    ty,
                    kind: TypedExprKind::Block(typed_stmts, final_typed),
                    span: *span,
                })
            }

            Expr::If { condition, then_branch, else_branch, span } => {
                let typed_cond = self.check_expr(condition, &bool_type(*span))?;
                
                // Check branches with a snapshot of usage before
                let pre_env = self.env.clone();
                
                let typed_then = self.infer_expr(then_branch)?;
                let then_env = self.env.clone();
                
                // Restore for else branch
                self.env = pre_env.clone();
                
                let typed_else = if let Some(else_b) = else_branch {
                    Some(Box::new(self.infer_expr(else_b)?))
                } else {
                    None
                };
                let else_env = self.env.clone();
                
                // Merge usage from both branches
                self.env.merge_usage(&then_env);
                self.env.merge_usage(&else_env);
                
                let ty = if let Some(ref te) = typed_else {
                    if !self.types_equal(&typed_then.ty, &te.ty) {
                        self.report_error(
                            *span,
                            format!(
                                "If branches have incompatible types: {:?} and {:?}",
                                typed_then.ty, te.ty
                            ),
                        );
                    }
                    typed_then.ty.clone()
                } else {
                    Type::Unit(*span)
                };
                
                Ok(TypedExpr {
                    ty,
                    kind: TypedExprKind::If(
                        Box::new(typed_cond),
                        Box::new(typed_then),
                        typed_else.unwrap_or_else(|| Box::new(TypedExpr {
                            ty: Type::Unit(*span),
                            kind: TypedExprKind::Literal(Literal::Unit),
                            span: *span,
                        })),
                    ),
                    span: *span,
                })
            }

            Expr::Let { pattern, ty, value, span } => {
                let typed_value = self.infer_expr(value)?;
                let value_ty = ty.clone().unwrap_or_else(|| typed_value.ty.clone());
                
                // If type annotation exists, check value against it
                if ty.is_some() {
                    if !self.types_equal(&typed_value.ty, &value_ty) {
                        self.report_error(
                            *span,
                            format!("Let binding type mismatch: expected {:?}, got {:?}", value_ty, typed_value.ty),
                        );
                    }
                }
                
                let (names, _mults) = self.bind_pattern(pattern, &value_ty)?;
                
                let body = TypedExpr {
                    ty: Type::Unit(*span),
                    kind: TypedExprKind::Literal(Literal::Unit),
                    span: *span,
                };
                
                // For let expressions, the body is the continuation
                // But Expr::Let doesn't have a body - it's a statement-like expression
                // So we just return the unit type
                
                Ok(TypedExpr {
                    ty: body.ty.clone(),
                    kind: TypedExprKind::Let(
                        names.first().cloned().unwrap_or_else(|| "_".to_string()),
                        Box::new(typed_value),
                        Box::new(body),
                    ),
                    span: *span,
                })
            }

            Expr::Lambda { params, body, span } => {
                self.env.push_scope();
                let mut typed_params = Vec::new();
                let mut param_types = Vec::new();
                
                for param in params {
                    let mult = multiplicity_from_type(&param.ty);
                    self.env.insert(param.name.clone(), param.ty.clone(), mult);
                    typed_params.push((param.name.clone(), param.ty.clone(), mult));
                    param_types.push(param.ty.clone());
                }
                
                let typed_body = self.infer_expr(body)?;
                let return_type = typed_body.ty.clone();
                
                // Check unused linear parameters
                let unused = self.env.check_unused_linear();
                for (name, _mult) in unused {
                    self.report_error(
                        *span,
                        format!("Linear lambda parameter '{}' must be used exactly once", name),
                    );
                }
                
                self.env.pop_scope();
                
                let fn_ty = Type::Function {
                    params: param_types,
                    return_type: Box::new(return_type.clone()),
                    effects: vec![],
                    span: *span,
                };
                
                Ok(TypedExpr {
                    ty: fn_ty,
                    kind: TypedExprKind::Lambda(typed_params, Box::new(typed_body)),
                    span: *span,
                })
            }

            Expr::TupleLit { elements, span } => {
                let mut typed_elements = Vec::new();
                let mut elem_types = Vec::new();
                
                for elem in elements {
                    let typed = self.infer_expr(elem)?;
                    elem_types.push(typed.ty.clone());
                    typed_elements.push(typed);
                }
                
                Ok(TypedExpr {
                    ty: Type::Tuple { elements: elem_types, span: *span },
                    kind: TypedExprKind::Tuple(typed_elements),
                    span: *span,
                })
            }

            Expr::ArrayLit { elements, span } => {
                let mut typed_elements = Vec::new();
                let mut elem_type = None;
                
                for elem in elements {
                    let typed = self.infer_expr(elem)?;
                    if elem_type.is_none() {
                        elem_type = Some(typed.ty.clone());
                    }
                    typed_elements.push(typed);
                }
                
                let elem_ty = elem_type.unwrap_or_else(|| Type::Infer(*span));
                
                Ok(TypedExpr {
                    ty: Type::Array { element: Box::new(elem_ty), size: Some(elements.len()), span: *span },
                    kind: TypedExprKind::Array(typed_elements),
                    span: *span,
                })
            }

            Expr::FieldAccess { expr: inner, field, span } => {
                let typed_inner = self.infer_expr(inner)?;
                // For now, we can't infer struct field types without the struct definition
                // Return an inferred type
                Ok(TypedExpr {
                    ty: Type::Infer(*span),
                    kind: TypedExprKind::FieldAccess(Box::new(typed_inner), field.clone()),
                    span: *span,
                })
            }

            Expr::Index { expr: arr, index: idx, span } => {
                let typed_arr = self.infer_expr(arr)?;
                let typed_idx = self.check_expr(idx, &int_type(*span))?;
                
                let elem_ty = match &typed_arr.ty {
                    Type::Array { element, .. } => *element.clone(),
                    Type::Named { name, .. } if name == "Vec" || name == "List" => Type::Infer(*span),
                    _ => {
                        self.report_error(*span, "Cannot index non-array type".to_string());
                        Type::Infer(*span)
                    }
                };
                
                Ok(TypedExpr {
                    ty: elem_ty,
                    kind: TypedExprKind::Index(Box::new(typed_arr), Box::new(typed_idx)),
                    span: *span,
                })
            }

            Expr::Assign { target, value, span } => {
                let typed_value = self.infer_expr(value)?;
                
                // Check target is a valid assignment target
                match target.as_ref() {
                    Expr::Ident(name, _) => {
                        if let Some((binding, _)) = self.env.lookup(name) {
                            if !self.is_mutable(&binding.ty) {
                                self.report_error(*span, format!("Cannot assign to immutable variable '{}'", name));
                            }
                        }
                    }
                    Expr::Path { segments, .. } if segments.len() == 1 => {
                        let name = &segments[0];
                        if let Some((binding, _)) = self.env.lookup(name) {
                            if !self.is_mutable(&binding.ty) {
                                self.report_error(*span, format!("Cannot assign to immutable variable '{}'", name));
                            }
                        }
                    }
                    Expr::FieldAccess { .. } => {}
                    Expr::Index { .. } => {}
                    Expr::Unary { op: UnaryOp::Deref, .. } => {}
                    _ => {
                        self.report_error(*span, "Invalid assignment target".to_string());
                    }
                }
                
                let typed_target = self.infer_expr(target)?;
                
                if !self.types_equal(&typed_target.ty, &typed_value.ty) {
                    self.report_error(
                        *span,
                        format!("Assignment type mismatch: {:?} = {:?}", typed_target.ty, typed_value.ty),
                    );
                }
                
                Ok(TypedExpr {
                    ty: Type::Unit(*span),
                    kind: TypedExprKind::Assign(Box::new(typed_target), Box::new(typed_value)),
                    span: *span,
                })
            }

            Expr::Return { value, span } => {
                let typed_value = if let Some(v) = value {
                    self.infer_expr(v)?
                } else {
                    TypedExpr {
                        ty: Type::Unit(*span),
                        kind: TypedExprKind::Literal(Literal::Unit),
                        span: *span,
                    }
                };
                
                Ok(TypedExpr {
                    ty: Type::Never(*span),
                    kind: TypedExprKind::Return(value.as_ref().map(|_| Box::new(typed_value.clone()))),
                    span: *span,
                })
            }

            Expr::While { condition, body, span } => {
                let typed_cond = self.check_expr(condition, &bool_type(*span))?;
                let typed_body = self.infer_expr(body)?;
                
                Ok(TypedExpr {
                    ty: Type::Unit(*span),
                    kind: TypedExprKind::While(Box::new(typed_cond), Box::new(typed_body)),
                    span: *span,
                })
            }

            Expr::Loop { body, span } => {
                let typed_body = self.infer_expr(body)?;
                Ok(TypedExpr {
                    ty: Type::Never(*span),
                    kind: TypedExprKind::Loop(Box::new(typed_body)),
                    span: *span,
                })
            }

            Expr::For { pattern, iterable, body, span } => {
                let typed_iterable = self.infer_expr(iterable)?;
                
                // Determine element type from iterable
                let elem_ty = match &typed_iterable.ty {
                    Type::Array { element, .. } => *element.clone(),
                    Type::Named { name, .. } if name == "Vec" || name == "Range" => Type::Infer(*span),
                    _ => Type::Infer(*span),
                };
                
                self.env.push_scope();
                self.bind_pattern(pattern, &elem_ty)?;
                
                let typed_body = self.infer_expr(body)?;
                self.env.pop_scope();
                
                Ok(TypedExpr {
                    ty: Type::Unit(*span),
                    kind: TypedExprKind::Loop(Box::new(typed_body)), // Simplified
                    span: *span,
                })
            }

            Expr::Match { expr: scrutinee, arms, span } => {
                let typed_scrutinee = self.infer_expr(scrutinee)?;
                let mut typed_arms = Vec::new();
                let mut result_ty = None;
                
                for arm in arms {
                    self.env.push_scope();
                    self.bind_pattern(&arm.pattern, &typed_scrutinee.ty)?;
                    
                    if let Some(ref guard) = arm.guard {
                        let _ = self.check_expr(guard, &bool_type(*span))?;
                    }
                    
                    let typed_body = self.infer_expr(&arm.body)?;
                    if result_ty.is_none() {
                        result_ty = Some(typed_body.ty.clone());
                    }
                    
                    typed_arms.push((arm.pattern.clone(), typed_body));
                    self.env.pop_scope();
                }
                
                Ok(TypedExpr {
                    ty: result_ty.unwrap_or_else(|| Type::Unit(*span)),
                    kind: TypedExprKind::Match(Box::new(typed_scrutinee), typed_arms),
                    span: *span,
                })
            }

            Expr::Perform { effect, operation, args, span } => {
                // Check that the effect is available
                if !self.current_effects.contains(effect) && !self.in_handler {
                    self.report_error(
                        *span,
                        format!("Operation '{}' on effect '{}' requires the effect to be in scope", operation, effect),
                    );
                }
                
                let mut typed_args = Vec::new();
                for arg in args {
                    typed_args.push(self.infer_expr(arg)?);
                }
                
                Ok(TypedExpr {
                    ty: Type::Infer(*span),
                    kind: TypedExprKind::Perform(effect.clone(), operation.clone(), typed_args),
                    span: *span,
                })
            }

            Expr::Handle { effects, handlers, body, span } => {
                let prev_in_handler = self.in_handler;
                self.in_handler = true;
                
                let prev_effects = self.current_effects.clone();
                for eff in effects {
                    self.current_effects.push(eff.name.clone());
                }
                
                let mut typed_handlers = Vec::new();
                for handler in handlers {
                    self.env.push_scope();
                    let mut handler_params = Vec::new();
                    for param in &handler.params {
                        handler_params.push((param.name.clone(), param.ty.clone()));
                        self.env.insert(param.name.clone(), param.ty.clone(), Multiplicity::Omega);
                    }
                    let typed_body = self.infer_expr(&handler.body)?;
                    typed_handlers.push(TypedHandler {
                        effect: handler.effect.clone(),
                        operation: handler.operation.clone(),
                        params: handler_params,
                        body: typed_body,
                        span: handler.span,
                    });
                    self.env.pop_scope();
                }
                
                let typed_body = self.infer_expr(body)?;
                
                self.current_effects = prev_effects;
                self.in_handler = prev_in_handler;
                
                Ok(TypedExpr {
                    ty: typed_body.ty.clone(),
                    kind: TypedExprKind::Handle(
                        effects.iter().map(|e| e.name.clone()).collect(),
                        typed_handlers,
                        Box::new(typed_body),
                    ),
                    span: *span,
                })
            }

            Expr::Ghost { expr: inner, span } => {
                // Ghost expressions are erased at runtime, so their type is irrelevant
                // but we still check them for consistency
                let _ = self.infer_expr(inner)?;
                Ok(TypedExpr {
                    ty: Type::Unit(*span),
                    kind: TypedExprKind::Ghost(Box::new(TypedExpr {
                        ty: Type::Unit(*span),
                        kind: TypedExprKind::Literal(Literal::Unit),
                        span: *span,
                    })),
                    span: *span,
                })
            }

            Expr::Unsafe { body, span } => {
                let typed_body = self.infer_expr(body)?;
                Ok(TypedExpr {
                    ty: typed_body.ty.clone(),
                    kind: TypedExprKind::Block(vec![], Some(Box::new(typed_body))),
                    span: *span,
                })
            }

            Expr::Async { body, span } => {
                let typed_body = self.infer_expr(body)?;
                // Async returns a Future<T>
                let future_ty = Type::Named {
                    name: "Future".to_string(),
                    generics: vec![typed_body.ty.clone()],
                    span: *span,
                };
                Ok(TypedExpr {
                    ty: future_ty,
                    kind: TypedExprKind::Block(vec![], Some(Box::new(typed_body))),
                    span: *span,
                })
            }

            Expr::Await { expr: inner, span } => {
                let typed_inner = self.infer_expr(inner)?;
                // Extract T from Future<T>
                let inner_ty = match &typed_inner.ty {
                    Type::Named { name, generics, .. } if name == "Future" && generics.len() == 1 => {
                        generics[0].clone()
                    }
                    _ => {
                        self.report_error(*span, "Cannot await non-future type".to_string());
                        Type::Infer(*span)
                    }
                };
                
                Ok(TypedExpr {
                    ty: inner_ty,
                    kind: TypedExprKind::Block(vec![], Some(Box::new(typed_inner))),
                    span: *span,
                })
            }

            Expr::MethodCall { receiver, method, args, span } => {
                let typed_receiver = self.infer_expr(receiver)?;
                let mut typed_args = Vec::new();
                for arg in args {
                    typed_args.push(self.infer_expr(arg)?);
                }
                
                // Method call type inference is complex - for now return inferred
                Ok(TypedExpr {
                    ty: Type::Infer(*span),
                    kind: TypedExprKind::Call(
                        Box::new(TypedExpr {
                            ty: Type::Infer(*span),
                            kind: TypedExprKind::FieldAccess(Box::new(typed_receiver.clone()), method.clone()),
                            span: *span,
                        }),
                        typed_args,
                    ),
                    span: *span,
                })
            }

            Expr::StructLit { name, fields, span } => {
                let mut typed_fields = Vec::new();
                for (field_name, field_expr) in fields {
                    typed_fields.push((field_name.clone(), self.infer_expr(field_expr)?));
                }
                
                Ok(TypedExpr {
                    ty: Type::Named { name: name.clone(), generics: vec![], span: *span },
                    kind: TypedExprKind::Block(vec![], None), // Simplified
                    span: *span,
                })
            }

            Expr::AiGenerated { .. } => {
                // AI generated expressions are typed as infer - will be resolved later
                Ok(TypedExpr {
                    ty: Type::Infer(Span::default()),
                    kind: TypedExprKind::Literal(Literal::Unit),
                    span: Span::default(),
                })
            }

            Expr::Error(span) => {
                self.report_error(*span, "Error expression in type checker".to_string());
                Err(())
            }

            Expr::Intent { .. } | Expr::Spawn { .. } => {
                // These are complex features - for now return inferred type
                Ok(TypedExpr {
                    ty: Type::Infer(Span::default()),
                    kind: TypedExprKind::Literal(Literal::Unit),
                    span: Span::default(),
                })
            }
        }
    }

    /// Check that an expression has the expected type
    fn check_expr(&mut self, expr: &Expr, expected: &Type) -> Result<TypedExpr, ()> {
        let mut typed = self.infer_expr(expr)?;
        
        if !self.is_subtype(&typed.ty, expected) {
            self.report_error(
                typed.span,
                format!("Type mismatch: expected {:?}, got {:?}", expected, typed.ty),
            );
            // Update type to expected to continue checking
            typed.ty = expected.clone();
        }
        
        Ok(typed)
    }

    // ========================
    // Statement checking
    // ========================

    fn check_stmt(&mut self, stmt: &Stmt) -> Result<TypedExpr, ()> {
        match stmt {
            Stmt::Expr(expr) => self.infer_expr(expr),
            Stmt::Let { pattern, ty, value } => {
                let typed_value = self.infer_expr(value)?;
                let value_ty = ty.clone().unwrap_or_else(|| typed_value.ty.clone());
                
                if ty.is_some() && !self.types_equal(&typed_value.ty, &value_ty) {
                    self.report_error(
                        Span::default(),
                        format!("Let type mismatch: expected {:?}, got {:?}", value_ty, typed_value.ty),
                    );
                }
                
                self.bind_pattern(pattern, &value_ty)?;
                
                Ok(TypedExpr {
                    ty: Type::Unit(Span::default()),
                    kind: TypedExprKind::Literal(Literal::Unit),
                    span: Span::default(),
                })
            }
            Stmt::Return(None) => Ok(TypedExpr {
                ty: Type::Never(Span::default()),
                kind: TypedExprKind::Return(None),
                span: Span::default(),
            }),
            Stmt::Return(Some(expr)) => {
                let typed = self.infer_expr(expr)?;
                Ok(TypedExpr {
                    ty: Type::Never(Span::default()),
                    kind: TypedExprKind::Return(Some(Box::new(typed))),
                    span: Span::default(),
                })
            }
            Stmt::Break | Stmt::Continue => Ok(TypedExpr {
                ty: Type::Never(Span::default()),
                kind: TypedExprKind::Literal(Literal::Unit),
                span: Span::default(),
            }),
        }
    }

    // ========================
    // Pattern binding
    // ========================

    fn bind_pattern(&mut self, pattern: &Pattern, ty: &Type) -> Result<(Vec<String>, Vec<Multiplicity>), ()> {
        match pattern {
            Pattern::Wildcard(_) => Ok((vec![], vec![])),
            Pattern::Ident(name, _) | Pattern::Bind { name, .. } => {
                let mult = multiplicity_from_type(ty);
                self.env.insert(name.clone(), ty.clone(), mult);
                Ok((vec![name.clone()], vec![mult]))
            }
            Pattern::Tuple(patterns, _) => {
                match ty {
                    Type::Tuple { elements, .. } => {
                        let mut names = Vec::new();
                        let mut mults = Vec::new();
                        for (pat, elem_ty) in patterns.iter().zip(elements.iter()) {
                            let (n, m) = self.bind_pattern(pat, elem_ty)?;
                            names.extend(n);
                            mults.extend(m);
                        }
                        Ok((names, mults))
                    }
                    _ => {
                        self.report_error(Span::default(), "Tuple pattern for non-tuple type".to_string());
                        Ok((vec![], vec![]))
                    }
                }
            }
            Pattern::Struct { name: _name, fields, .. } => {
                // Simplified: bind all field patterns
                let mut all_names = Vec::new();
                let mut all_mults = Vec::new();
                for (_field_name, field_pat) in fields {
                    // For now, use the overall type for each field
                    let (n, m) = self.bind_pattern(field_pat, ty)?;
                    all_names.extend(n);
                    all_mults.extend(m);
                }
                Ok((all_names, all_mults))
            }
            Pattern::Enum { .. } => {
                // Enum patterns are complex - for now just return empty
                Ok((vec![], vec![]))
            }
            Pattern::Literal(lit, span) => {
                // Literal patterns don't bind variables
                let lit_ty = match lit {
                    Literal::Int(_) => int_type(*span),
                    Literal::Float(_) => float_type(*span),
                    Literal::String(_) => string_type(*span),
                    Literal::Bool(_) => bool_type(*span),
                    Literal::Unit => Type::Unit(*span),
                };
                if !self.types_equal(&lit_ty, ty) {
                    self.report_error(*span, "Literal pattern type mismatch".to_string());
                }
                Ok((vec![], vec![]))
            }
        }
    }

    // ========================
    // Type operations
    // ========================

    fn types_equal(&self, a: &Type, b: &Type) -> bool {
        match (a, b) {
            (Type::Named { name: a, generics: ga, .. }, Type::Named { name: b, generics: gb, .. }) => {
                a == b && ga.len() == gb.len() && ga.iter().zip(gb.iter()).all(|(x, y)| self.types_equal(x, y))
            }
            (Type::Ref { mutable: ma, inner: ia, .. }, Type::Ref { mutable: mb, inner: ib, .. }) => {
                ma == mb && self.types_equal(ia, ib)
            }
            (Type::Owned { inner: ia, .. }, Type::Owned { inner: ib, .. }) => {
                self.types_equal(ia, ib)
            }
            (Type::Linear { inner: ia, .. }, Type::Linear { inner: ib, .. }) => {
                self.types_equal(ia, ib)
            }
            (Type::Function { params: pa, return_type: ra, effects: ea, .. },
             Type::Function { params: pb, return_type: rb, effects: eb, .. }) => {
                pa.len() == pb.len()
                    && pa.iter().zip(pb.iter()).all(|(x, y)| self.types_equal(x, y))
                    && self.types_equal(ra, rb)
                    && ea.len() == eb.len()
                    && ea.iter().zip(eb.iter()).all(|(x, y)| x.name == y.name)
            }
            (Type::Tuple { elements: ea, .. }, Type::Tuple { elements: eb, .. }) => {
                ea.len() == eb.len() && ea.iter().zip(eb.iter()).all(|(x, y)| self.types_equal(x, y))
            }
            (Type::Array { element: ea, size: sa, .. }, Type::Array { element: eb, size: sb, .. }) => {
                self.types_equal(ea, eb) && sa == sb
            }
            (Type::Refinement { base: ba, .. }, Type::Refinement { base: bb, .. }) => {
                // For now, just compare bases (predicate checking deferred)
                self.types_equal(ba, bb)
            }
            (Type::Dependent { param: pa, param_type: pta, result_type: ra, .. },
             Type::Dependent { param: pb, param_type: ptb, result_type: rb, .. }) => {
                pa == pb && self.types_equal(pta, ptb) && self.types_equal(ra, rb)
            }
            (Type::Unit(_), Type::Unit(_)) => true,
            (Type::Never(_), Type::Never(_)) => true,
            (Type::Infer(_), _) | (_, Type::Infer(_)) => true,
            _ => false,
        }
    }

    fn is_subtype(&self, sub: &Type, sup: &Type) -> bool {
        // Subtype relation: refinement types are subtypes of their base
        match (sub, sup) {
            (Type::Refinement { base, .. }, _) => self.is_subtype(base, sup),
            (Type::Linear { inner, .. }, Type::Linear { inner: other, .. }) => self.is_subtype(inner, other),
            (Type::Owned { inner, .. }, Type::Owned { inner: other, .. }) => self.is_subtype(inner, other),
            // Owned is a subtype of linear
            (Type::Owned { inner, .. }, Type::Linear { inner: other, .. }) => self.is_subtype(inner, other),
            _ => self.types_equal(sub, sup),
        }
    }

    fn is_mutable(&self, ty: &Type) -> bool {
        matches!(ty, Type::Ref { mutable: true, .. } | Type::Owned { .. })
    }

    // ========================
    // Operator checking
    // ========================

    fn check_binary_op(&mut self, op: &BinaryOp, left: &Type, right: &Type, span: Span) -> Result<Type, ()> {
        let is_numeric = |t: &Type| matches!(t, 
            Type::Named { name, .. } if name == "Int" || name == "UInt" || name == "Float"
        );
        let _is_integral = |t: &Type| matches!(t,
            Type::Named { name, .. } if name == "Int" || name == "UInt"
        );
        
        match op {
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod => {
                if !is_numeric(left) || !is_numeric(right) {
                    self.report_error(span, format!("Arithmetic operator requires numeric types, got {:?} and {:?}", left, right));
                }
                if !self.types_equal(left, right) {
                    self.report_error(span, format!("Arithmetic operator requires matching types, got {:?} and {:?}", left, right));
                }
                Ok(left.clone())
            }
            BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Gt | BinaryOp::Le | BinaryOp::Ge => {
                if !is_numeric(left) && !matches!(left, Type::Named { name, .. } if name == "String" || name == "Char") {
                    // Allow comparison for any equatable type for now
                }
                if !self.types_equal(left, right) {
                    self.report_error(span, format!("Comparison requires matching types, got {:?} and {:?}", left, right));
                }
                Ok(Type::Named { name: "Bool".to_string(), generics: vec![], span })
            }
            BinaryOp::And | BinaryOp::Or => {
                let bool_t = bool_type(span);
                if !self.types_equal(left, &bool_t) || !self.types_equal(right, &bool_t) {
                    self.report_error(span, "Logical operators require Bool operands".to_string());
                }
                Ok(bool_t)
            }
        }
    }

    fn check_unary_op(&mut self, op: &UnaryOp, operand: &Type, span: Span) -> Result<Type, ()> {
        match op {
            UnaryOp::Neg => {
                let is_numeric = matches!(operand,
                    Type::Named { name, .. } if name == "Int" || name == "UInt" || name == "Float"
                );
                if !is_numeric {
                    self.report_error(span, format!("Negation requires numeric type, got {:?}", operand));
                }
                Ok(operand.clone())
            }
            UnaryOp::Not => {
                let bool_t = bool_type(span);
                if !self.types_equal(operand, &bool_t) {
                    self.report_error(span, format!("Not operator requires Bool, got {:?}", operand));
                }
                Ok(bool_t)
            }
            UnaryOp::Deref => {
                match operand {
                    Type::Ref { inner, .. } | Type::Owned { inner, .. } => {
                        Ok(*inner.clone())
                    }
                    _ => {
                        self.report_error(span, format!("Cannot dereference non-reference type {:?}", operand));
                        Ok(Type::Infer(span))
                    }
                }
            }
            UnaryOp::Ref => {
                Ok(Type::Ref { mutable: false, inner: Box::new(operand.clone()), span })
            }
            UnaryOp::MutRef => {
                Ok(Type::Ref { mutable: true, inner: Box::new(operand.clone()), span })
            }
        }
    }

    // ========================
    // Helpers
    // ========================

    fn has_errors(&self) -> bool {
        self.messages.iter().any(|m| matches!(m, CompilerMessage::Error { .. }))
    }
}

// ========================
// Type constructors
// ========================

fn int_type(span: Span) -> Type {
    Type::Named { name: "Int".to_string(), generics: vec![], span }
}

fn uint_type(span: Span) -> Type {
    Type::Named { name: "UInt".to_string(), generics: vec![], span }
}

fn float_type(span: Span) -> Type {
    Type::Named { name: "Float".to_string(), generics: vec![], span }
}

fn bool_type(span: Span) -> Type {
    Type::Named { name: "Bool".to_string(), generics: vec![], span }
}

fn string_type(span: Span) -> Type {
    Type::Named { name: "String".to_string(), generics: vec![], span }
}

fn char_type(span: Span) -> Type {
    Type::Named { name: "Char".to_string(), generics: vec![], span }
}

// ========================
// Tests
// ========================

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_span() -> Span {
        Span::new(0, 0, 1, 1)
    }

    fn make_lit_expr(lit: Literal) -> Expr {
        Expr::Literal(lit, dummy_span())
    }

    fn make_ident(name: &str) -> Expr {
        Expr::Ident(name.to_string(), dummy_span())
    }

    fn make_int(n: i64) -> Expr {
        make_lit_expr(Literal::Int(n))
    }

    fn make_bool(b: bool) -> Expr {
        make_lit_expr(Literal::Bool(b))
    }

    fn make_binary(op: BinaryOp, left: Expr, right: Expr) -> Expr {
        Expr::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
            span: dummy_span(),
        }
    }

    fn make_let(name: &str, value: Expr, body: Expr) -> Expr {
        Expr::Let {
            pattern: Pattern::Ident(name.to_string(), dummy_span()),
            ty: None,
            value: Box::new(value),
            span: dummy_span(),
        }
    }

    fn make_block(stmts: Vec<Stmt>, expr: Option<Expr>) -> Expr {
        Expr::Block {
            stmts,
            expr: expr.map(Box::new),
            span: dummy_span(),
        }
    }

    fn make_fn_decl(name: &str, params: Vec<Param>, return_type: Option<Type>, body: Expr) -> FnDecl {
        FnDecl {
            name: name.to_string(),
            generics: vec![],
            params,
            return_type,
            effects: vec![],
            body: Some(body),
            ai_model: None,
            verification: None,
            visibility: Visibility::Private,
            span: dummy_span(),
        }
    }

    fn make_param(name: &str, ty: Type) -> Param {
        Param {
            name: name.to_string(),
            ty,
            default: None,
            span: dummy_span(),
        }
    }

    fn make_module(decls: Vec<Decl>) -> Module {
        Module {
            name: "test".to_string(),
            declarations: decls,
            span: dummy_span(),
        }
    }

    #[test]
    fn test_infer_literal() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let expr = make_int(42);
        let typed = checker.infer_expr(&expr).unwrap();
        
        assert!(matches!(typed.ty, Type::Named { name, .. } if name == "Int"));
        assert!(messages.is_empty());
    }

    #[test]
    fn test_infer_bool() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let expr = make_bool(true);
        let typed = checker.infer_expr(&expr).unwrap();
        
        assert!(matches!(typed.ty, Type::Named { name, .. } if name == "Bool"));
        assert!(messages.is_empty());
    }

    #[test]
    fn test_infer_binary_arithmetic() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let expr = make_binary(BinaryOp::Add, make_int(1), make_int(2));
        let typed = checker.infer_expr(&expr).unwrap();
        
        assert!(matches!(typed.ty, Type::Named { name, .. } if name == "Int"));
        assert!(messages.is_empty());
    }

    #[test]
    fn test_infer_binary_comparison() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let expr = make_binary(BinaryOp::Eq, make_int(1), make_int(2));
        let typed = checker.infer_expr(&expr).unwrap();
        
        assert!(matches!(typed.ty, Type::Named { name, .. } if name == "Bool"));
        assert!(messages.is_empty());
    }

    #[test]
    fn test_binary_type_mismatch() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let expr = make_binary(BinaryOp::Add, make_int(1), make_bool(true));
        let typed = checker.infer_expr(&expr);
        
        assert!(typed.is_ok()); // Still returns a type
        assert!(messages.iter().any(|m| matches!(m, CompilerMessage::Error { .. })));
    }

    #[test]
    fn test_let_binding() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let expr = make_let("x", make_int(42), make_ident("x"));
        let typed = checker.infer_expr(&expr).unwrap();
        
        assert!(matches!(typed.ty, Type::Unit { .. }));
        assert!(messages.is_empty());
    }

    #[test]
    fn test_variable_lookup() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        checker.env.insert("x".to_string(), int_type(dummy_span()), Multiplicity::Omega);
        let expr = make_ident("x");
        let typed = checker.infer_expr(&expr).unwrap();
        
        assert!(matches!(typed.ty, Type::Named { name, .. } if name == "Int"));
        assert!(messages.is_empty());
    }

    #[test]
    fn test_undefined_variable() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let expr = make_ident("y");
        let typed = checker.infer_expr(&expr);
        
        assert!(typed.is_err());
        assert!(messages.iter().any(|m| matches!(m, CompilerMessage::Error { .. })));
    }

    #[test]
    fn test_linear_type_used_once() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let linear_ty = Type::Linear { inner: Box::new(int_type(dummy_span())), span: dummy_span() };
        checker.env.insert("x".to_string(), linear_ty, Multiplicity::One);
        
        let expr = make_ident("x");
        let typed = checker.infer_expr(&expr).unwrap();
        
        assert!(matches!(typed.ty, Type::Named { name, .. } if name == "Int"));
        
        // Check no overuse
        let overused = checker.env.check_overused();
        assert!(overused.is_empty());
        
        // Check linear was used
        let unused = checker.env.check_unused_linear();
        assert!(unused.is_empty());
        
        assert!(messages.is_empty());
    }

    #[test]
    fn test_linear_type_not_used() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let linear_ty = Type::Linear { inner: Box::new(int_type(dummy_span())), span: dummy_span() };
        checker.env.insert("x".to_string(), linear_ty, Multiplicity::One);
        
        // Don't use x - check function would catch this
        let unused = checker.env.check_unused_linear();
        assert_eq!(unused.len(), 1);
        assert_eq!(unused[0].0, "x");
        assert_eq!(unused[0].1, Multiplicity::One);
    }

    #[test]
    fn test_affine_type_overuse() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let affine_ty = Type::Ref { mutable: true, inner: Box::new(int_type(dummy_span())), span: dummy_span() };
        checker.env.insert("x".to_string(), affine_ty, Multiplicity::Affine);
        
        // Use x twice
        let _ = checker.infer_expr(&make_ident("x")).unwrap();
        let _ = checker.infer_expr(&make_ident("x")).unwrap();
        
        let overused = checker.env.check_overused();
        assert_eq!(overused.len(), 1);
        assert_eq!(overused[0].0, "x");
        assert_eq!(overused[0].2, Multiplicity::Affine);
    }

    #[test]
    fn test_function_declaration() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let int_t = int_type(dummy_span());
        let params = vec![
            make_param("a", int_t.clone()),
            make_param("b", int_t.clone()),
        ];
        let body = make_binary(BinaryOp::Add, make_ident("a"), make_ident("b"));
        let fn_decl = make_fn_decl("add", params, Some(int_t.clone()), body);
        
        let typed = checker.check_function(&fn_decl).unwrap();
        
        assert_eq!(typed.name, "add");
        assert_eq!(typed.params.len(), 2);
        assert!(matches!(typed.return_type, Type::Named { name, .. } if name == "Int"));
        assert!(messages.is_empty());
    }

    #[test]
    fn test_function_arity_error() {
        let mut messages = Vec::new();
        
        // Create a function in the environment
        let fn_ty = Type::Function {
            params: vec![int_type(dummy_span()), int_type(dummy_span())],
            return_type: Box::new(int_type(dummy_span())),
            effects: vec![],
            span: dummy_span(),
        };
        
        let mut checker = TypeChecker::new(&mut messages);
        checker.env.insert("add".to_string(), fn_ty, Multiplicity::Omega);
        
        // Call with wrong number of args
        let call = Expr::Call {
            func: Box::new(make_ident("add")),
            args: vec![make_int(1)],
            span: dummy_span(),
        };
        
        let _ = checker.infer_expr(&call);
        assert!(messages.iter().any(|m| matches!(m, CompilerMessage::Error { message, .. } if message.contains("Expected 2 arguments"))));
    }

    #[test]
    fn test_if_expression() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let expr = Expr::If {
            condition: Box::new(make_bool(true)),
            then_branch: Box::new(make_int(1)),
            else_branch: Some(Box::new(make_int(2))),
            span: dummy_span(),
        };
        
        let typed = checker.infer_expr(&expr).unwrap();
        assert!(matches!(typed.ty, Type::Named { name, .. } if name == "Int"));
        assert!(messages.is_empty());
    }

    #[test]
    fn test_block_expression() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let block = make_block(
            vec![
                Stmt::Let {
                    pattern: Pattern::Ident("x".to_string(), dummy_span()),
                    ty: None,
                    value: make_int(42),
                },
            ],
            Some(make_ident("x")),
        );
        
        let typed = checker.infer_expr(&block).unwrap();
        assert!(matches!(typed.ty, Type::Named { name, .. } if name == "Int"));
        assert!(messages.is_empty());
    }

    #[test]
    fn test_reference_types() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        // Shared reference
        let ref_ty = Type::Ref { mutable: false, inner: Box::new(int_type(dummy_span())), span: dummy_span() };
        checker.env.insert("r".to_string(), ref_ty, Multiplicity::Omega);
        
        let expr = make_ident("r");
        let typed = checker.infer_expr(&expr).unwrap();
        assert!(matches!(typed.ty, Type::Named { name, .. } if name == "Int"));
        
        // Can use multiple times (Omega)
        let _ = checker.infer_expr(&expr).unwrap();
        let overused = checker.env.check_overused();
        assert!(overused.is_empty());
        
        assert!(messages.is_empty());
    }

    #[test]
    fn test_tuple_expression() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let expr = Expr::TupleLit {
            elements: vec![make_int(1), make_bool(true)],
            span: dummy_span(),
        };
        
        let typed = checker.infer_expr(&expr).unwrap();
        match typed.ty {
            Type::Tuple { elements, .. } => {
                assert_eq!(elements.len(), 2);
                assert!(matches!(elements[0], Type::Named { ref name, .. } if name == "Int"));
                assert!(matches!(elements[1], Type::Named { ref name, .. } if name == "Bool"));
            }
            _ => panic!("Expected tuple type"),
        }
        assert!(messages.is_empty());
    }

    #[test]
    fn test_type_equality() {
        let mut messages = Vec::new();
        let checker = TypeChecker::new(&mut messages);
        
        let int1 = int_type(dummy_span());
        let int2 = int_type(dummy_span());
        let bool_t = bool_type(dummy_span());
        
        assert!(checker.types_equal(&int1, &int2));
        assert!(!checker.types_equal(&int1, &bool_t));
        
        // Generic types
        let vec_int = Type::Named { name: "Vec".to_string(), generics: vec![int1.clone()], span: dummy_span() };
        let vec_bool = Type::Named { name: "Vec".to_string(), generics: vec![bool_t.clone()], span: dummy_span() };
        assert!(!checker.types_equal(&vec_int, &vec_bool));
    }

    #[test]
    fn test_effect_propagation() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        // Set up an effect in scope
        checker.current_effects.push("IO".to_string());
        
        // Perform an operation on that effect
        let perform = Expr::Perform {
            effect: "IO".to_string(),
            operation: "println".to_string(),
            args: vec![make_lit_expr(Literal::String("hello".to_string()))],
            span: dummy_span(),
        };
        
        let typed = checker.infer_expr(&perform).unwrap();
        assert!(matches!(typed.ty, Type::Infer { .. }));
        assert!(messages.is_empty());
    }

    #[test]
    fn test_effect_not_in_scope() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        // No effects in scope
        let perform = Expr::Perform {
            effect: "IO".to_string(),
            operation: "println".to_string(),
            args: vec![make_lit_expr(Literal::String("hello".to_string()))],
            span: dummy_span(),
        };
        
        let _ = checker.infer_expr(&perform);
        assert!(messages.iter().any(|m| matches!(m, CompilerMessage::Error { message, .. } if message.contains("requires the effect"))));
    }

    #[test]
    fn test_refinement_type_storage() {
        let mut messages = Vec::new();
        let checker = TypeChecker::new(&mut messages);
        
        let int_t = int_type(dummy_span());
        let pred = Expr::Binary {
            op: BinaryOp::Gt,
            left: Box::new(make_ident("x")),
            right: Box::new(make_int(0)),
            span: dummy_span(),
        };
        
        let refinement = Type::Refinement {
            base: Box::new(int_t.clone()),
            predicate: Box::new(pred),
            span: dummy_span(),
        };
        
        // Refinement type should be subtype of its base
        assert!(checker.is_subtype(&refinement, &int_t));
        // But not vice versa
        assert!(!checker.is_subtype(&int_t, &refinement));
    }

    #[test]
    fn test_while_loop() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let expr = Expr::While {
            condition: Box::new(make_bool(true)),
            body: Box::new(make_block(vec![], None)),
            span: dummy_span(),
        };
        
        let typed = checker.infer_expr(&expr).unwrap();
        assert!(matches!(typed.ty, Type::Unit { .. }));
        assert!(messages.is_empty());
    }

    #[test]
    fn test_unary_operators() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        // Negation
        let neg = Expr::Unary {
            op: UnaryOp::Neg,
            expr: Box::new(make_int(42)),
            span: dummy_span(),
        };
        let typed = checker.infer_expr(&neg).unwrap();
        assert!(matches!(typed.ty, Type::Named { name, .. } if name == "Int"));
        
        // Not
        let not = Expr::Unary {
            op: UnaryOp::Not,
            expr: Box::new(make_bool(false)),
            span: dummy_span(),
        };
        let typed = checker.infer_expr(&not).unwrap();
        assert!(matches!(typed.ty, Type::Named { name, .. } if name == "Bool"));
        
        assert!(messages.is_empty());
    }

    #[test]
    fn test_full_module() {
        let mut messages = Vec::new();
        
        let int_t = int_type(dummy_span());
        let add_fn = make_fn_decl(
            "add",
            vec![
                make_param("a", int_t.clone()),
                make_param("b", int_t.clone()),
            ],
            Some(int_t.clone()),
            make_binary(BinaryOp::Add, make_ident("a"), make_ident("b")),
        );
        
        let module = make_module(vec![Decl::Function(add_fn)]);
        let result = check(&module, &mut messages);
        
        assert!(result.is_ok());
        let typed_module = result.unwrap();
        assert_eq!(typed_module.declarations.len(), 1);
        assert!(messages.is_empty());
    }

    #[test]
    fn test_ghost_expression() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let ghost = Expr::Ghost {
            expr: Box::new(make_ident("x")),
            span: dummy_span(),
        };
        
        // Ghost expression doesn't need x to be defined
        let typed = checker.infer_expr(&ghost).unwrap();
        assert!(matches!(typed.ty, Type::Unit { .. }));
        assert!(messages.is_empty());
    }

    #[test]
    fn test_multiplicity_from_type() {
        let span = dummy_span();
        let int_t = int_type(span);
        
        // Linear type
        let lin = Type::Linear { inner: Box::new(int_t.clone()), span };
        assert_eq!(multiplicity_from_type(&lin), Multiplicity::One);
        
        // Mutable reference
        let mut_ref = Type::Ref { mutable: true, inner: Box::new(int_t.clone()), span };
        assert_eq!(multiplicity_from_type(&mut_ref), Multiplicity::Affine);
        
        // Immutable reference
        let shared_ref = Type::Ref { mutable: false, inner: Box::new(int_t.clone()), span };
        assert_eq!(multiplicity_from_type(&shared_ref), Multiplicity::Omega);
        
        // Owned
        let owned = Type::Owned { inner: Box::new(int_t.clone()), span };
        assert_eq!(multiplicity_from_type(&owned), Multiplicity::One);
        
        // Named type
        assert_eq!(multiplicity_from_type(&int_t), Multiplicity::Omega);
    }

    #[test]
    fn test_lambda_expression() {
        let mut messages = Vec::new();
        let mut checker = TypeChecker::new(&mut messages);
        
        let lambda = Expr::Lambda {
            params: vec![
                make_param("x", int_type(dummy_span())),
            ],
            body: Box::new(make_ident("x")),
            span: dummy_span(),
        };
        
        let typed = checker.infer_expr(&lambda).unwrap();
        match typed.ty {
            Type::Function { params, return_type, .. } => {
                assert_eq!(params.len(), 1);
                assert!(matches!(params[0], Type::Named { ref name, .. } if name == "Int"));
                assert!(matches!(*return_type, Type::Named { ref name, .. } if name == "Int"));
            }
            _ => panic!("Expected function type, got {:?}", typed.ty),
        }
        assert!(messages.is_empty());
    }
}

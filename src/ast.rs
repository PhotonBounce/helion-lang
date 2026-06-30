use crate::Span;

/// Abstract Syntax Tree for Helion
///
/// This AST represents the surface syntax of Helion before type checking.
/// After type checking, it becomes TypedAst with type annotations.

/// A module is a file containing declarations
#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    pub name: String,
    pub declarations: Vec<Decl>,
    pub span: Span,
}

/// Top-level declarations
#[derive(Debug, Clone, PartialEq)]
pub enum Decl {
    Function(FnDecl),
    Struct(StructDecl),
    Enum(EnumDecl),
    Trait(TraitDecl),
    Impl(ImplDecl),
    Intent(IntentDecl),
    Actor(ActorDecl),
    Import(ImportDecl),
    Const(ConstDecl),
}

/// Function declaration
#[derive(Debug, Clone, PartialEq)]
pub struct FnDecl {
    pub name: String,
    pub generics: Vec<GenericParam>,
    pub params: Vec<Param>,
    pub return_type: Option<Type>,
    pub effects: Vec<Effect>,
    pub body: Option<Expr>,
    pub ai_model: Option<String>,
    pub verification: Option<VerificationBlock>,
    pub visibility: Visibility,
    pub span: Span,
}

/// Parameter in a function signature
#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: String,
    pub ty: Type,
    pub default: Option<Expr>,
    pub span: Span,
}

/// Generic parameter
#[derive(Debug, Clone, PartialEq)]
pub struct GenericParam {
    pub name: String,
    pub bounds: Vec<TraitBound>,
    pub span: Span,
}

/// Trait bound for generics
#[derive(Debug, Clone, PartialEq)]
pub struct TraitBound {
    pub trait_name: String,
    pub span: Span,
}

/// Visibility modifier
#[derive(Debug, Clone, PartialEq)]
pub enum Visibility {
    Public,
    Private,
    Internal,
    Package,
}

/// Type expressions
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    /// Named type (e.g., Int, Vec, MyStruct)
    Named {
        name: String,
        generics: Vec<Type>,
        span: Span,
    },
    /// Reference type &T or &mut T
    Ref {
        mutable: bool,
        inner: Box<Type>,
        span: Span,
    },
    /// Owned type ^T
    Owned {
        inner: Box<Type>,
        span: Span,
    },
    /// Linear type lin T
    Linear {
        inner: Box<Type>,
        span: Span,
    },
    /// Function type fn(T) -> U
    Function {
        params: Vec<Type>,
        return_type: Box<Type>,
        effects: Vec<Effect>,
        span: Span,
    },
    /// Tuple type (T1, T2, ...)
    Tuple {
        elements: Vec<Type>,
        span: Span,
    },
    /// Array type [T; N]
    Array {
        element: Box<Type>,
        size: Option<usize>,
        span: Span,
    },
    /// Refinement type {x: T | pred}
    Refinement {
        base: Box<Type>,
        predicate: Box<Expr>,
        span: Span,
    },
    /// Dependent type (x: T) -> U(x)
    Dependent {
        param: String,
        param_type: Box<Type>,
        result_type: Box<Type>,
        span: Span,
    },
    /// Unit type ()
    Unit(Span),
    /// Never type !
    Never(Span),
    /// Placeholder for inference
    Infer(Span),
}

/// Effect in a function signature
#[derive(Debug, Clone, PartialEq)]
pub struct Effect {
    pub name: String,
    pub args: Vec<Expr>,
    pub span: Span,
}

/// Verification block
#[derive(Debug, Clone, PartialEq)]
pub struct VerificationBlock {
    pub preconditions: Vec<Expr>,
    pub postconditions: Vec<Expr>,
    pub invariants: Vec<Expr>,
    pub span: Span,
}

/// Expressions
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// Literal value
    Literal(Literal, Span),
    /// Variable reference
    Ident(String, Span),
    /// Path expression (e.g., std::io::println)
    Path {
        segments: Vec<String>,
        span: Span,
    },
    /// Function call
    Call {
        func: Box<Expr>,
        args: Vec<Expr>,
        span: Span,
    },
    /// Method call
    MethodCall {
        receiver: Box<Expr>,
        method: String,
        args: Vec<Expr>,
        span: Span,
    },
    /// Binary operation
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
        span: Span,
    },
    /// Unary operation
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
        span: Span,
    },
    /// Block expression
    Block {
        stmts: Vec<Stmt>,
        expr: Option<Box<Expr>>,
        span: Span,
    },
    /// if expression
    If {
        condition: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Option<Box<Expr>>,
        span: Span,
    },
    /// match expression
    Match {
        expr: Box<Expr>,
        arms: Vec<MatchArm>,
        span: Span,
    },
    /// loop expression
    Loop {
        body: Box<Expr>,
        span: Span,
    },
    /// while loop
    While {
        condition: Box<Expr>,
        body: Box<Expr>,
        span: Span,
    },
    /// for loop
    For {
        pattern: Pattern,
        iterable: Box<Expr>,
        body: Box<Expr>,
        span: Span,
    },
    /// Let binding
    Let {
        pattern: Pattern,
        ty: Option<Type>,
        value: Box<Expr>,
        span: Span,
    },
    /// Assignment
    Assign {
        target: Box<Expr>,
        value: Box<Expr>,
        span: Span,
    },
    /// Return expression
    Return {
        value: Option<Box<Expr>>,
        span: Span,
    },
    /// Lambda/closure expression
    Lambda {
        params: Vec<Param>,
        body: Box<Expr>,
        span: Span,
    },
    /// Struct literal
    StructLit {
        name: String,
        fields: Vec<(String, Expr)>,
        span: Span,
    },
    /// Field access
    FieldAccess {
        expr: Box<Expr>,
        field: String,
        span: Span,
    },
    /// Index expression
    Index {
        expr: Box<Expr>,
        index: Box<Expr>,
        span: Span,
    },
    /// Tuple literal
    TupleLit {
        elements: Vec<Expr>,
        span: Span,
    },
    /// Array literal
    ArrayLit {
        elements: Vec<Expr>,
        span: Span,
    },
    /// Effect operation (perform)
    Perform {
        effect: String,
        operation: String,
        args: Vec<Expr>,
        span: Span,
    },
    /// Handle expression
    Handle {
        effects: Vec<Effect>,
        handlers: Vec<Handler>,
        body: Box<Expr>,
        span: Span,
    },
    /// Async expression
    Async {
        body: Box<Expr>,
        span: Span,
    },
    /// Await expression
    Await {
        expr: Box<Expr>,
        span: Span,
    },
    /// Spawn expression
    Spawn {
        expr: Box<Expr>,
        on: Option<Box<Expr>>,
        span: Span,
    },
    /// Intent expression
    Intent {
        description: String,
        decl: Box<Decl>,
        span: Span,
    },
    /// AI-generated expression
    AiGenerated {
        model: String,
        spec: String,
        span: Span,
    },
    /// Ghost expression (erased at runtime)
    Ghost {
        expr: Box<Expr>,
        span: Span,
    },
    /// Unsafe block
    Unsafe {
        body: Box<Expr>,
        span: Span,
    },
    /// Error placeholder
    Error(Span),
}

/// Literal values
#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Int(i64),
    Float(f64),
    String(String),
    Bool(bool),
    Unit,
}

/// Binary operators
#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    Add, Sub, Mul, Div, Mod,
    Eq, Ne, Lt, Gt, Le, Ge,
    And, Or,
}

/// Unary operators
#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Neg, Not, Deref, Ref, MutRef,
}

/// Statements
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Expr(Expr),
    Let {
        pattern: Pattern,
        ty: Option<Type>,
        value: Expr,
    },
    Return(Option<Expr>),
    Break,
    Continue,
}

/// Patterns for matching and binding
#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    Wildcard(Span),
    Ident(String, Span),
    Tuple(Vec<Pattern>, Span),
    Struct {
        name: String,
        fields: Vec<(String, Pattern)>,
        span: Span,
    },
    Enum {
        name: String,
        variant: String,
        payload: Option<Box<Pattern>>,
        span: Span,
    },
    Literal(Literal, Span),
    Bind {
        name: String,
        pattern: Box<Pattern>,
        span: Span,
    },
}

/// Match arm
#[derive(Debug, Clone, PartialEq)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub guard: Option<Expr>,
    pub body: Expr,
    pub span: Span,
}

/// Effect handler
#[derive(Debug, Clone, PartialEq)]
pub struct Handler {
    pub effect: String,
    pub operation: String,
    pub params: Vec<Param>,
    pub body: Expr,
    pub span: Span,
}

/// Struct declaration
#[derive(Debug, Clone, PartialEq)]
pub struct StructDecl {
    pub name: String,
    pub generics: Vec<GenericParam>,
    pub fields: Vec<StructField>,
    pub visibility: Visibility,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructField {
    pub name: String,
    pub ty: Type,
    pub default: Option<Expr>,
    pub span: Span,
}

/// Enum declaration
#[derive(Debug, Clone, PartialEq)]
pub struct EnumDecl {
    pub name: String,
    pub generics: Vec<GenericParam>,
    pub variants: Vec<EnumVariant>,
    pub visibility: Visibility,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumVariant {
    pub name: String,
    pub fields: Vec<Type>,
    pub span: Span,
}

/// Trait declaration
#[derive(Debug, Clone, PartialEq)]
pub struct TraitDecl {
    pub name: String,
    pub generics: Vec<GenericParam>,
    pub methods: Vec<FnDecl>,
    pub visibility: Visibility,
    pub span: Span,
}

/// Impl declaration
#[derive(Debug, Clone, PartialEq)]
pub struct ImplDecl {
    pub trait_name: Option<String>,
    pub for_type: Type,
    pub methods: Vec<FnDecl>,
    pub span: Span,
}

/// Intent declaration
#[derive(Debug, Clone, PartialEq)]
pub struct IntentDecl {
    pub description: String,
    pub target: Box<Decl>,
    pub ai_model: Option<String>,
    pub span: Span,
}

/// Actor declaration
#[derive(Debug, Clone, PartialEq)]
pub struct ActorDecl {
    pub name: String,
    pub state: Vec<StructField>,
    pub handlers: Vec<FnDecl>,
    pub visibility: Visibility,
    pub span: Span,
}

/// Import declaration
#[derive(Debug, Clone, PartialEq)]
pub struct ImportDecl {
    pub path: Vec<String>,
    pub alias: Option<String>,
    pub span: Span,
}

/// Const declaration
#[derive(Debug, Clone, PartialEq)]
pub struct ConstDecl {
    pub name: String,
    pub ty: Type,
    pub value: Expr,
    pub visibility: Visibility,
    pub span: Span,
}

use crate::{CompilerMessage, Span};
use crate::ast::*;
use crate::token::Token;

/// Recursive descent parser for Helion
pub struct Parser<'a> {
    tokens: &'a [(Token, Span)],
    position: usize,
    messages: &'a mut Vec<CompilerMessage>,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [(Token, Span)], messages: &'a mut Vec<CompilerMessage>) -> Self {
        Self { tokens, position: 0, messages }
    }

    pub fn parse(&mut self) -> Result<Module, Vec<CompilerMessage>> {
        let mut declarations = Vec::new();
        let start_span = self.current_span();

        // Parse module declaration if present
        let name = if self.match_token(&Token::Module) {
            let name = self.expect_ident("module name")?;
            self.expect_semicolon();
            name
        } else {
            "main".to_string()
        };

        while !self.is_at_end() {
            match self.parse_decl() {
                Some(decl) => declarations.push(decl),
                None => {
                    if !self.is_at_end() {
                        self.advance();
                    }
                }
            }
        }

        let end_span = self.current_span();
        Ok(Module {
            name,
            declarations,
            span: Span::merge(&start_span, &end_span),
        })
    }

    fn parse_decl(&mut self) -> Option<Decl> {
        let visibility = self.parse_visibility();

        if self.match_token(&Token::Fn) {
            Some(Decl::Function(self.parse_fn_decl(visibility)?))
        } else if self.match_token(&Token::Struct) {
            Some(Decl::Struct(self.parse_struct_decl(visibility)?))
        } else if self.match_token(&Token::Enum) {
            Some(Decl::Enum(self.parse_enum_decl(visibility)?))
        } else if self.match_token(&Token::Trait) {
            Some(Decl::Trait(self.parse_trait_decl(visibility)?))
        } else if self.match_token(&Token::Impl) {
            Some(Decl::Impl(self.parse_impl_decl()?))
        } else if self.match_token(&Token::Intent) {
            Some(Decl::Intent(self.parse_intent_decl()?))
        } else if self.match_token(&Token::Actor) {
            Some(Decl::Actor(self.parse_actor_decl(visibility)?))
        } else if self.match_token(&Token::Import) {
            Some(Decl::Import(self.parse_import_decl()?))
        } else if self.match_token(&Token::Const) {
            Some(Decl::Const(self.parse_const_decl(visibility)?))
        } else {
            None
        }
    }

    fn parse_fn_decl(&mut self, visibility: Visibility) -> Option<FnDecl> {
        let start_span = self.prev_span();
        let name = self.expect_ident("function name")?;

        let generics = self.parse_generics();
        self.expect_token(&Token::LParen, "(")?;
        let params = self.parse_params()?;
        self.expect_token(&Token::RParen, ")")?;

        let return_type = if self.match_token(&Token::Arrow) {
            Some(self.parse_type()?)
        } else {
            None
        };

        let effects = if self.match_token(&Token::Requires) {
            self.parse_effects()
        } else {
            Vec::new()
        };

        let ai_model = if self.match_token(&Token::By) {
            Some(self.expect_ident("AI model")?)
        } else {
            None
        };

        let verification = if self.check(&Token::Verified) {
            Some(self.parse_verification_block()?)
        } else {
            None
        };

        let body = if self.match_token(&Token::Assign) {
            // Shorthand: fn foo() = expr
            Some(Expr::Block {
                stmts: vec![Stmt::Return(Some(self.parse_expr()?))],
                expr: None,
                span: self.current_span(),
            })
        } else if self.match_token(&Token::LBrace) {
            Some(self.parse_block()?)
        } else {
            None
        };

        // Optional semicolon for declarations without bodies (e.g., trait signatures)
        if self.check(&Token::Semicolon) {
            self.advance();
        }

        let end_span = self.current_span();
        Some(FnDecl {
            name,
            generics,
            params,
            return_type,
            effects,
            body,
            ai_model,
            verification,
            visibility,
            span: Span::merge(&start_span, &end_span),
        })
    }

    fn parse_struct_decl(&mut self, visibility: Visibility) -> Option<StructDecl> {
        let start_span = self.prev_span();
        let name = self.expect_ident("struct name")?;
        let generics = self.parse_generics();
        self.expect_token(&Token::LBrace, "{")?;

        let mut fields = Vec::new();
        while !self.check(&Token::RBrace) && !self.is_at_end() {
            let field_name = self.expect_ident("field name")?;
            self.expect_token(&Token::Colon, ":")?;
            let ty = self.parse_type()?;
            let default = if self.match_token(&Token::Assign) {
                Some(self.parse_expr()?)
            } else {
                None
            };
            fields.push(StructField {
                name: field_name,
                ty,
                default,
                span: self.current_span(),
            });
            if !self.match_token(&Token::Comma) {
                break;
            }
        }

        self.expect_token(&Token::RBrace, "}")?;
        let end_span = self.current_span();
        Some(StructDecl {
            name,
            generics,
            fields,
            visibility,
            span: Span::merge(&start_span, &end_span),
        })
    }

    fn parse_enum_decl(&mut self, visibility: Visibility) -> Option<EnumDecl> {
        let start_span = self.prev_span();
        let name = self.expect_ident("enum name")?;
        let generics = self.parse_generics();
        self.expect_token(&Token::LBrace, "{")?;

        let mut variants = Vec::new();
        while !self.check(&Token::RBrace) && !self.is_at_end() {
            let variant_name = self.expect_ident("variant name")?;
            let mut fields = Vec::new();
            if self.match_token(&Token::LParen) {
                while !self.check(&Token::RParen) && !self.is_at_end() {
                    fields.push(self.parse_type()?);
                    if !self.match_token(&Token::Comma) {
                        break;
                    }
                }
                self.expect_token(&Token::RParen, ")")?;
            }
            variants.push(EnumVariant {
                name: variant_name,
                fields,
                span: self.current_span(),
            });
            if !self.match_token(&Token::Comma) {
                break;
            }
        }

        self.expect_token(&Token::RBrace, "}")?;
        let end_span = self.current_span();
        Some(EnumDecl {
            name,
            generics,
            variants,
            visibility,
            span: Span::merge(&start_span, &end_span),
        })
    }

    fn parse_params(&mut self) -> Option<Vec<Param>> {
        let mut params = Vec::new();
        while !self.check(&Token::RParen) && !self.is_at_end() {
            let name = self.expect_ident("parameter name")?;
            self.expect_token(&Token::Colon, ":")?;
            let ty = self.parse_type()?;
            let default = if self.match_token(&Token::Assign) {
                Some(self.parse_expr()?)
            } else {
                None
            };
            params.push(Param {
                name,
                ty,
                default,
                span: self.current_span(),
            });
            if !self.match_token(&Token::Comma) {
                break;
            }
        }
        Some(params)
    }

    fn parse_type(&mut self) -> Option<Type> {
        let start_span = self.current_span();

        if self.match_token(&Token::Ref) {
            let mutable = self.match_token(&Token::Mut);
            let inner = Box::new(self.parse_type()?);
            return Some(Type::Ref {
                mutable,
                inner,
                span: Span::merge(&start_span, &self.current_span()),
            });
        }

        if self.match_token(&Token::Caret) {
            let inner = Box::new(self.parse_type()?);
            return Some(Type::Owned {
                inner,
                span: Span::merge(&start_span, &self.current_span()),
            });
        }

        if self.match_token(&Token::Linear) {
            let inner = Box::new(self.parse_type()?);
            return Some(Type::Linear {
                inner,
                span: Span::merge(&start_span, &self.current_span()),
            });
        }

        if self.match_token(&Token::Fn) {
            self.expect_token(&Token::LParen, "(")?;
            let mut params = Vec::new();
            while !self.check(&Token::RParen) && !self.is_at_end() {
                params.push(self.parse_type()?);
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
            self.expect_token(&Token::RParen, ")")?;
            let return_type = if self.match_token(&Token::Arrow) {
                Box::new(self.parse_type()?)
            } else {
                Box::new(Type::Unit(self.current_span()))
            };
            let effects = if self.match_token(&Token::Requires) {
                self.parse_effects()
            } else {
                Vec::new()
            };
            return Some(Type::Function {
                params,
                return_type,
                effects,
                span: Span::merge(&start_span, &self.current_span()),
            });
        }

        if self.match_token(&Token::LParen) {
            if self.match_token(&Token::RParen) {
                return Some(Type::Unit(start_span));
            }
            let mut elements = Vec::new();
            elements.push(self.parse_type()?);
            while self.match_token(&Token::Comma) {
                elements.push(self.parse_type()?);
            }
            self.expect_token(&Token::RParen, ")")?;
            return Some(Type::Tuple {
                elements,
                span: Span::merge(&start_span, &self.current_span()),
            });
        }

        // Named type
        let name = self.expect_ident("type name")?;
        let mut generics = Vec::new();
        if self.match_token(&Token::Less) {
            while !self.check(&Token::Greater) && !self.is_at_end() {
                generics.push(self.parse_type()?);
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
            self.expect_token(&Token::Greater, ">")?;
        }
        Some(Type::Named {
            name,
            generics,
            span: Span::merge(&start_span, &self.current_span()),
        })
    }

    fn parse_expr(&mut self) -> Option<Expr> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Option<Expr> {
        let mut expr = self.parse_or()?;
        if self.match_token(&Token::Assign) {
            let value = self.parse_expr()?;
            let span = expr.span().merge(&value.span());
            expr = Expr::Assign {
                target: Box::new(expr),
                value: Box::new(value),
                span,
            };
        }
        Some(expr)
    }

    fn parse_or(&mut self) -> Option<Expr> { self.parse_binary(&[Token::Or], Self::parse_and) }
    fn parse_and(&mut self) -> Option<Expr> { self.parse_binary(&[Token::And], Self::parse_equality) }
    fn parse_equality(&mut self) -> Option<Expr> { self.parse_binary(&[Token::Equal, Token::NotEqual], Self::parse_comparison) }
    fn parse_comparison(&mut self) -> Option<Expr> { self.parse_binary(&[Token::Less, Token::Greater, Token::LessEqual, Token::GreaterEqual], Self::parse_addition) }
    fn parse_addition(&mut self) -> Option<Expr> { self.parse_binary(&[Token::Plus, Token::Minus], Self::parse_multiplication) }
    fn parse_multiplication(&mut self) -> Option<Expr> { self.parse_binary(&[Token::Star, Token::Slash, Token::Percent], Self::parse_unary) }

    fn parse_binary(&mut self, ops: &[Token], next: fn(&mut Self) -> Option<Expr>) -> Option<Expr> {
        let mut left = next(self)?;
        while let Some(op) = self.match_any(ops) {
            let right = next(self)?;
            let span = left.span().merge(&right.span());
            left = Expr::Binary {
                op: token_to_op(op)?,
                left: Box::new(left),
                right: Box::new(right),
                span,
            };
        }
        Some(left)
    }

    fn parse_unary(&mut self) -> Option<Expr> {
        let start_span = self.current_span();
        if self.match_token(&Token::Minus) {
            let expr = self.parse_unary()?;
            return Some(Expr::Unary {
                op: UnaryOp::Neg,
                expr: Box::new(expr),
                span: Span::merge(&start_span, &self.current_span()),
            });
        }
        if self.match_token(&Token::Not) {
            let expr = self.parse_unary()?;
            return Some(Expr::Unary {
                op: UnaryOp::Not,
                expr: Box::new(expr),
                span: Span::merge(&start_span, &self.current_span()),
            });
        }
        self.parse_call()
    }

    fn parse_call(&mut self) -> Option<Expr> {
        let mut expr = self.parse_primary()?;
        loop {
            if self.match_token(&Token::LParen) {
                let mut args = Vec::new();
                while !self.check(&Token::RParen) && !self.is_at_end() {
                    args.push(self.parse_expr()?);
                    if !self.match_token(&Token::Comma) {
                        break;
                    }
                }
                self.expect_token(&Token::RParen, ")")?;
                let span = expr.span().merge(&self.current_span());
                expr = Expr::Call {
                    func: Box::new(expr),
                    args,
                    span,
                };
            } else if self.match_token(&Token::Dot) {
                let field = self.expect_ident("field name")?;
                let span = expr.span().merge(&self.current_span());
                expr = Expr::FieldAccess {
                    expr: Box::new(expr),
                    field,
                    span,
                };
            } else if self.match_token(&Token::LBracket) {
                let index = self.parse_expr()?;
                self.expect_token(&Token::RBracket, "]")?;
                let span = expr.span().merge(&self.current_span());
                expr = Expr::Index {
                    expr: Box::new(expr),
                    index: Box::new(index),
                    span,
                };
            } else if self.match_token(&Token::LBrace) {
                // Struct literal: Name { field: expr, ... }
                let name = match &expr {
                    Expr::Ident(n, _) => n.clone(),
                    Expr::Path { segments, .. } => segments.join("::"),
                    _ => {
                        self.report_error("Expected struct name before '{'".to_string());
                        break;
                    }
                };
                let mut fields = Vec::new();
                while !self.check(&Token::RBrace) && !self.is_at_end() {
                    let field_name = self.expect_ident("field name")?;
                    let value = if self.match_token(&Token::Colon) {
                        self.parse_expr()?
                    } else {
                        Expr::Ident(field_name.clone(), self.current_span())
                    };
                    fields.push((field_name, value));
                    if !self.match_token(&Token::Comma) {
                        break;
                    }
                }
                self.expect_token(&Token::RBrace, "}")?;
                let span = expr.span().merge(&self.current_span());
                expr = Expr::StructLit { name, fields, span };
            } else {
                break;
            }
        }
        Some(expr)
    }

    fn parse_primary(&mut self) -> Option<Expr> {
        let start_span = self.current_span();

        if self.match_token(&Token::LParen) {
            if self.match_token(&Token::RParen) {
                return Some(Expr::Literal(Literal::Unit, start_span));
            }
            let expr = self.parse_expr()?;
            if self.match_token(&Token::Comma) {
                let mut elements = vec![expr];
                while !self.check(&Token::RParen) && !self.is_at_end() {
                    elements.push(self.parse_expr()?);
                    if !self.match_token(&Token::Comma) {
                        break;
                    }
                }
                self.expect_token(&Token::RParen, ")")?;
                let span = Span::merge(&start_span, &self.current_span());
                return Some(Expr::TupleLit { elements, span });
            }
            self.expect_token(&Token::RParen, ")")?;
            return Some(expr);
        }

        if self.match_token(&Token::LBracket) {
            if self.match_token(&Token::RBracket) {
                let span = Span::merge(&start_span, &self.current_span());
                return Some(Expr::ArrayLit { elements: Vec::new(), span });
            }
            let mut elements = Vec::new();
            while !self.check(&Token::RBracket) && !self.is_at_end() {
                elements.push(self.parse_expr()?);
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
            self.expect_token(&Token::RBracket, "]")?;
            let span = Span::merge(&start_span, &self.current_span());
            return Some(Expr::ArrayLit { elements, span });
        }

        if let Some(lit) = self.parse_literal() {
            return Some(lit);
        }

        if self.match_token(&Token::If) {
            return self.parse_if();
        }

        if self.match_token(&Token::Match) {
            return self.parse_match();
        }

        if self.match_token(&Token::Loop) {
            self.expect_token(&Token::LBrace, "{")?;
            let body = self.parse_block()?;
            let span = Span::merge(&start_span, &body.span());
            return Some(Expr::Loop { body: Box::new(body), span });
        }

        if self.match_token(&Token::While) {
            let condition = self.parse_expr()?;
            self.expect_token(&Token::LBrace, "{")?;
            let body = self.parse_block()?;
            let span = Span::merge(&start_span, &body.span());
            return Some(Expr::While { condition: Box::new(condition), body: Box::new(body), span });
        }

        if self.match_token(&Token::For) {
            let pattern = self.parse_pattern()?;
            self.expect_token(&Token::In, "in")?;
            let iterable = self.parse_expr()?;
            self.expect_token(&Token::LBrace, "{")?;
            let body = self.parse_block()?;
            let span = Span::merge(&start_span, &body.span());
            return Some(Expr::For { pattern, iterable: Box::new(iterable), body: Box::new(body), span });
        }

        if self.match_token(&Token::Let) {
            return self.parse_let();
        }

        if self.match_token(&Token::Return) {
            let value = if self.check_expr_start() {
                Some(self.parse_expr()?)
            } else {
                None
            };
            let span = Span::merge(&start_span, &self.current_span());
            return Some(Expr::Return { value: value.map(Box::new), span });
        }

        if self.match_token(&Token::Break) {
            return Some(Expr::Break);
        }

        if self.match_token(&Token::Continue) {
            return Some(Expr::Continue);
        }

        if self.match_token(&Token::Unsafe) {
            self.expect_token(&Token::LBrace, "{")?;
            let body = self.parse_block()?;
            let span = Span::merge(&start_span, &body.span());
            return Some(Expr::Unsafe { body: Box::new(body), span });
        }

        if self.match_token(&Token::Async) {
            self.expect_token(&Token::LBrace, "{")?;
            let body = self.parse_block()?;
            let span = Span::merge(&start_span, &body.span());
            return Some(Expr::Async { body: Box::new(body), span });
        }

        if self.match_token(&Token::Await) {
            let expr = self.parse_expr()?;
            let span = Span::merge(&start_span, &self.current_span());
            return Some(Expr::Await { expr: Box::new(expr), span });
        }

        if self.match_token(&Token::Spawn) {
            let expr = self.parse_expr()?;
            let span = Span::merge(&start_span, &self.current_span());
            return Some(Expr::Spawn { expr: Box::new(expr), on: None, span });
        }

        if self.match_token(&Token::Ghost) {
            let expr = self.parse_expr()?;
            let span = Span::merge(&start_span, &self.current_span());
            return Some(Expr::Ghost { expr: Box::new(expr), span });
        }

        if self.match_token(&Token::Perform) {
            let effect = self.expect_ident("effect name")?;
            self.expect_token(&Token::Dot, ".")?;
            let operation = self.expect_ident("operation name")?;
            self.expect_token(&Token::LParen, "(")?;
            let mut args = Vec::new();
            while !self.check(&Token::RParen) && !self.is_at_end() {
                args.push(self.parse_expr()?);
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
            self.expect_token(&Token::RParen, ")")?;
            let span = Span::merge(&start_span, &self.current_span());
            return Some(Expr::Perform { effect, operation, args, span });
        }

        if self.match_token(&Token::Fn) {
            self.expect_token(&Token::LParen, "(")?;
            let params = self.parse_params()?;
            self.expect_token(&Token::RParen, ")")?;
            let _return_type = if self.match_token(&Token::Arrow) {
                Some(self.parse_type()?)
            } else {
                None
            };
            let body = if self.match_token(&Token::Assign) {
                self.parse_expr()?
            } else {
                self.expect_token(&Token::LBrace, "{")?;
                self.parse_block()?
            };
            let span = Span::merge(&start_span, &self.current_span());
            return Some(Expr::Lambda { params, body: Box::new(body), span });
        }

        if self.match_token(&Token::Ref) {
            let mutable = self.match_token(&Token::Mut);
            let expr = self.parse_unary()?;
            let span = Span::merge(&start_span, &self.current_span());
            return Some(Expr::Unary {
                op: if mutable { UnaryOp::MutRef } else { UnaryOp::Ref },
                expr: Box::new(expr),
                span,
            });
        }

        // Identifier or path
        if let Some(ident) = self.peek_ident() {
            self.advance();
            let mut segments = vec![ident.clone()];
            while self.match_token(&Token::DoubleColon) {
                segments.push(self.expect_ident("path segment")?);
            }
            if segments.len() == 1 {
                return Some(Expr::Ident(ident, start_span));
            } else {
                return Some(Expr::Path { segments, span: Span::merge(&start_span, &self.current_span()) });
            }
        }

        self.report_error(format!("Unexpected token: {:?}", self.current()));
        Some(Expr::Error(start_span))
    }

    fn parse_literal(&mut self) -> Option<Expr> {
        let span = self.current_span();
        match self.current() {
            Token::Int(n) => { let n = *n; self.advance(); Some(Expr::Literal(Literal::Int(n), span)) }
            Token::Float(n) => { let n = *n; self.advance(); Some(Expr::Literal(Literal::Float(n), span)) }
            Token::String(s) => { let s = s.clone(); self.advance(); Some(Expr::Literal(Literal::String(s), span)) }
            Token::Bool(b) => { let b = *b; self.advance(); Some(Expr::Literal(Literal::Bool(b), span)) }
            _ => None,
        }
    }

    fn parse_if(&mut self) -> Option<Expr> {
        let start_span = self.prev_span();
        let condition = self.parse_expr()?;
        self.expect_token(&Token::LBrace, "{")?;
        let then_branch = self.parse_block()?;
        let else_branch = if self.match_token(&Token::Else) {
            if self.match_token(&Token::If) {
                Some(Box::new(self.parse_if()?))
            } else {
                self.expect_token(&Token::LBrace, "{")?;
                Some(Box::new(self.parse_block()?))
            }
        } else {
            None
        };
        let span = Span::merge(&start_span, &self.current_span());
        Some(Expr::If { condition: Box::new(condition), then_branch: Box::new(then_branch), else_branch, span })
    }

    fn parse_match(&mut self) -> Option<Expr> {
        let start_span = self.prev_span();
        let expr = self.parse_expr()?;
        self.expect_token(&Token::LBrace, "{")?;
        let mut arms = Vec::new();
        while !self.check(&Token::RBrace) && !self.is_at_end() {
            let pattern = self.parse_pattern()?;
            let guard = if self.match_token(&Token::If) {
                Some(self.parse_expr()?)
            } else {
                None
            };
            self.expect_token(&Token::FatArrow, "=>")?;
            let body = self.parse_expr()?;
            arms.push(MatchArm { pattern, guard, body, span: self.current_span() });
            if !self.match_token(&Token::Comma) {
                break;
            }
        }
        self.expect_token(&Token::RBrace, "}")?;
        let span = Span::merge(&start_span, &self.current_span());
        Some(Expr::Match { expr: Box::new(expr), arms, span })
    }

    fn parse_block(&mut self) -> Option<Expr> {
        let start_span = self.prev_span();
        let mut stmts = Vec::new();
        let mut final_expr = None;
        while !self.check(&Token::RBrace) && !self.is_at_end() {
            if self.check_expr_start() {
                let expr = self.parse_expr()?;
                if self.check(&Token::RBrace) || self.is_at_end() {
                    final_expr = Some(Box::new(expr));
                    break;
                } else {
                    stmts.push(Stmt::Expr(expr));
                }
            } else if self.match_token(&Token::Let) {
                stmts.push(self.parse_let_stmt()?);
            } else if self.match_token(&Token::Return) {
                let value = if self.check_expr_start() {
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                stmts.push(Stmt::Return(value));
            } else if self.match_token(&Token::Break) {
                stmts.push(Stmt::Break);
            } else if self.match_token(&Token::Continue) {
                stmts.push(Stmt::Continue);
            } else {
                break;
            }
            if self.match_token(&Token::Semicolon) {
                // optional semicolon
            }
        }
        self.expect_token(&Token::RBrace, "}")?;
        let span = Span::merge(&start_span, &self.current_span());
        Some(Expr::Block { stmts, expr: final_expr, span })
    }

    fn parse_let(&mut self) -> Option<Expr> {
        let pattern = self.parse_pattern()?;
        let ty = if self.match_token(&Token::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };
        self.expect_token(&Token::Assign, "=")?;
        let value = self.parse_expr()?;
        let span = pattern.span().merge(&value.span());
        Some(Expr::Let { pattern, ty, value: Box::new(value), span })
    }

    fn parse_let_stmt(&mut self) -> Option<Stmt> {
        let pattern = self.parse_pattern()?;
        let ty = if self.match_token(&Token::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };
        self.expect_token(&Token::Assign, "=")?;
        let value = self.parse_expr()?;
        Some(Stmt::Let { pattern, ty, value })
    }

    fn parse_pattern(&mut self) -> Option<Pattern> {
        let start_span = self.current_span();
        if self.match_token(&Token::Underscore) {
            return Some(Pattern::Wildcard(start_span));
        }
        if let Some(lit) = self.parse_literal() {
            let span = lit.span();
            return match lit {
                Expr::Literal(lit, _) => Some(Pattern::Literal(lit, span)),
                _ => None,
            };
        }
        if self.match_token(&Token::LParen) {
            let mut patterns = Vec::new();
            while !self.check(&Token::RParen) && !self.is_at_end() {
                patterns.push(self.parse_pattern()?);
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
            self.expect_token(&Token::RParen, ")")?;
            let span = Span::merge(&start_span, &self.current_span());
            return Some(Pattern::Tuple(patterns, span));
        }
        let name = self.expect_ident("pattern name")?;
        // Enum variant with path: Name::Variant or Name::Variant(pat)
        if self.match_token(&Token::DoubleColon) {
            let variant = self.expect_ident("variant name")?;
            let payload = if self.check(&Token::LParen) {
                self.expect_token(&Token::LParen, "(")?;
                let pat = self.parse_pattern()?;
                self.expect_token(&Token::RParen, ")")?;
                Some(Box::new(pat))
            } else {
                None
            };
            let span = Span::merge(&start_span, &self.current_span());
            return Some(Pattern::Enum {
                name,
                variant,
                payload,
                span,
            });
        }
        // Constructor pattern: Variant(pat) (e.g., Some(n))
        if self.check(&Token::LParen) {
            self.expect_token(&Token::LParen, "(")?;
            let pat = self.parse_pattern()?;
            self.expect_token(&Token::RParen, ")")?;
            let span = Span::merge(&start_span, &self.current_span());
            return Some(Pattern::Enum {
                name: String::new(),
                variant: name,
                payload: Some(Box::new(pat)),
                span,
            });
        }
        // Struct pattern: Name { field: pat, ... }
        if self.check(&Token::LBrace) {
            self.expect_token(&Token::LBrace, "{")?;
            let mut fields = Vec::new();
            while !self.check(&Token::RBrace) && !self.is_at_end() {
                let field_name = self.expect_ident("field name")?;
                let pattern = if self.match_token(&Token::Colon) {
                    self.parse_pattern()?
                } else {
                    Pattern::Ident(field_name.clone(), self.current_span())
                };
                fields.push((field_name, pattern));
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
            self.expect_token(&Token::RBrace, "}")?;
            let span = Span::merge(&start_span, &self.current_span());
            return Some(Pattern::Struct { name, fields, span });
        }
        if self.match_token(&Token::At) {
            let pattern = Box::new(self.parse_pattern()?);
            let span = Span::merge(&start_span, &self.current_span());
            return Some(Pattern::Bind { name, pattern, span });
        }
        Some(Pattern::Ident(name, start_span))
    }

    fn parse_generics(&mut self) -> Vec<GenericParam> {
        let mut generics = Vec::new();
        if self.match_token(&Token::Less) {
            while !self.check(&Token::Greater) && !self.is_at_end() {
                let name = self.expect_ident("generic parameter").unwrap_or_default();
                generics.push(GenericParam { name, bounds: Vec::new(), span: self.current_span() });
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
            self.expect_token(&Token::Greater, ">");
        }
        generics
    }

    fn parse_effects(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        if self.match_token(&Token::LParen) {
            // Empty effects: ()
            self.expect_token(&Token::RParen, ")");
            return effects;
        }
        let name = self.expect_ident("effect name").unwrap_or_default();
        effects.push(Effect { name, args: Vec::new(), span: self.current_span() });
        while self.match_token(&Token::Plus) {
            let name = self.expect_ident("effect name").unwrap_or_default();
            effects.push(Effect { name, args: Vec::new(), span: self.current_span() });
        }
        effects
    }

    fn parse_visibility(&mut self) -> Visibility {
        if self.match_token(&Token::Pub) {
            Visibility::Public
        } else if self.match_token(&Token::Private) {
            Visibility::Private
        } else if self.match_token(&Token::Internal) {
            Visibility::Internal
        } else if self.match_token(&Token::Package) {
            Visibility::Package
        } else {
            Visibility::Private
        }
    }

    fn parse_trait_decl(&mut self, visibility: Visibility) -> Option<TraitDecl> {
        let start_span = self.prev_span();
        let name = self.expect_ident("trait name")?;
        let generics = self.parse_generics();
        self.expect_token(&Token::LBrace, "{")?;

        let mut methods = Vec::new();
        while !self.check(&Token::RBrace) && !self.is_at_end() {
            let vis = self.parse_visibility();
            if self.match_token(&Token::Fn) {
                methods.push(self.parse_fn_decl(vis)?);
            } else {
                self.report_error(format!("Expected 'fn' in trait body but found {:?}", self.current()));
                self.synchronize();
                break;
            }
        }

        self.expect_token(&Token::RBrace, "}")?;
        let end_span = self.current_span();
        Some(TraitDecl {
            name,
            generics,
            methods,
            visibility,
            span: Span::merge(&start_span, &end_span),
        })
    }

    fn parse_impl_decl(&mut self) -> Option<ImplDecl> {
        let start_span = self.prev_span();
        let trait_name = if !self.check(&Token::For) {
            Some(self.expect_ident("trait name")?)
        } else {
            None
        };
        self.expect_token(&Token::For, "for")?;
        let for_type = self.parse_type()?;
        self.expect_token(&Token::LBrace, "{")?;

        let mut methods = Vec::new();
        while !self.check(&Token::RBrace) && !self.is_at_end() {
            let vis = self.parse_visibility();
            if self.match_token(&Token::Fn) {
                methods.push(self.parse_fn_decl(vis)?);
            } else {
                self.report_error(format!("Expected 'fn' in impl body but found {:?}", self.current()));
                self.synchronize();
                break;
            }
        }

        self.expect_token(&Token::RBrace, "}")?;
        let end_span = self.current_span();
        Some(ImplDecl {
            trait_name,
            for_type,
            methods,
            span: Span::merge(&start_span, &end_span),
        })
    }

    fn parse_intent_decl(&mut self) -> Option<IntentDecl> {
        let start_span = self.prev_span();
        let description = if let Token::String(s) = self.current() {
            let s = s.clone();
            self.advance();
            s
        } else {
            self.report_error(format!("Expected intent description string but found {:?}", self.current()));
            return None;
        };

        let ai_model = if self.match_token(&Token::By) {
            Some(self.expect_ident("AI model")?)
        } else {
            None
        };

        let target = self.parse_decl()?;
        let end_span = self.current_span();
        Some(IntentDecl {
            description,
            target: Box::new(target),
            ai_model,
            span: Span::merge(&start_span, &end_span),
        })
    }

    fn parse_actor_decl(&mut self, visibility: Visibility) -> Option<ActorDecl> {
        let start_span = self.prev_span();
        let name = self.expect_ident("actor name")?;
        self.expect_token(&Token::LBrace, "{")?;

        let mut state = Vec::new();
        if self.match_token(&Token::State) {
            self.expect_token(&Token::LBrace, "{")?;
            while !self.check(&Token::RBrace) && !self.is_at_end() {
                let field_name = self.expect_ident("state field name")?;
                self.expect_token(&Token::Colon, ":")?;
                let ty = self.parse_type()?;
                let default = if self.match_token(&Token::Assign) {
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                state.push(StructField {
                    name: field_name,
                    ty,
                    default,
                    span: self.current_span(),
                });
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
            self.expect_token(&Token::RBrace, "}")?;
        }

        let mut handlers = Vec::new();
        while self.match_token(&Token::Handle) {
            let handler_name = self.expect_ident("handler name")?;
            self.expect_token(&Token::LParen, "(")?;
            let params = self.parse_params()?;
            self.expect_token(&Token::RParen, ")")?;
            let return_type = if self.match_token(&Token::Arrow) {
                Some(self.parse_type()?)
            } else {
                None
            };
            self.expect_token(&Token::LBrace, "{")?;
            let body = self.parse_block()?;
            let end_span = self.current_span();
            handlers.push(FnDecl {
                name: handler_name,
                generics: Vec::new(),
                params,
                return_type,
                effects: Vec::new(),
                body: Some(body),
                ai_model: None,
                verification: None,
                visibility: Visibility::Private,
                span: Span::merge(&start_span, &end_span),
            });
        }

        self.expect_token(&Token::RBrace, "}")?;
        let end_span = self.current_span();
        Some(ActorDecl {
            name,
            state,
            handlers,
            visibility,
            span: Span::merge(&start_span, &end_span),
        })
    }

    fn parse_import_decl(&mut self) -> Option<ImportDecl> {
        let start_span = self.prev_span();
        let mut path = Vec::new();
        path.push(self.expect_ident("import path segment")?);
        while self.match_token(&Token::DoubleColon) {
            path.push(self.expect_ident("import path segment")?);
        }
        let alias = if self.match_token(&Token::As) {
            Some(self.expect_ident("alias")?)
        } else {
            None
        };
        self.expect_semicolon();
        let end_span = self.current_span();
        Some(ImportDecl {
            path,
            alias,
            span: Span::merge(&start_span, &end_span),
        })
    }

    fn parse_const_decl(&mut self, visibility: Visibility) -> Option<ConstDecl> {
        let start_span = self.prev_span();
        let name = self.expect_ident("constant name")?;
        self.expect_token(&Token::Colon, ":")?;
        let ty = self.parse_type()?;
        self.expect_token(&Token::Assign, "=")?;
        let value = self.parse_expr()?;
        self.expect_semicolon();
        let end_span = self.current_span();
        Some(ConstDecl {
            name,
            ty,
            value,
            visibility,
            span: Span::merge(&start_span, &end_span),
        })
    }

    fn parse_verification_block(&mut self) -> Option<VerificationBlock> {
        let start_span = self.prev_span();
        self.expect_token(&Token::LBrace, "{")?;

        let mut preconditions = Vec::new();
        let mut postconditions = Vec::new();
        let mut invariants = Vec::new();

        while !self.check(&Token::RBrace) && !self.is_at_end() {
            if self.match_token(&Token::Preconditions) {
                self.expect_token(&Token::LBrace, "{")?;
                while !self.check(&Token::RBrace) && !self.is_at_end() {
                    preconditions.push(self.parse_expr()?);
                    if !self.match_token(&Token::Comma) && !self.check(&Token::RBrace) {
                        self.report_error("Expected ',' or '}' in preconditions".to_string());
                        break;
                    }
                }
                self.expect_token(&Token::RBrace, "}")?;
            } else if self.match_token(&Token::Postconditions) {
                self.expect_token(&Token::LBrace, "{")?;
                while !self.check(&Token::RBrace) && !self.is_at_end() {
                    postconditions.push(self.parse_expr()?);
                    if !self.match_token(&Token::Comma) && !self.check(&Token::RBrace) {
                        self.report_error("Expected ',' or '}' in postconditions".to_string());
                        break;
                    }
                }
                self.expect_token(&Token::RBrace, "}")?;
            } else if self.match_token(&Token::Invariant) {
                if self.check(&Token::LBrace) {
                    self.expect_token(&Token::LBrace, "{")?;
                    while !self.check(&Token::RBrace) && !self.is_at_end() {
                        invariants.push(self.parse_expr()?);
                        if !self.match_token(&Token::Comma) && !self.check(&Token::RBrace) {
                            self.report_error("Expected ',' or '}' in invariants".to_string());
                            break;
                        }
                    }
                    self.expect_token(&Token::RBrace, "}")?;
                } else {
                    invariants.push(self.parse_expr()?);
                }
            } else {
                self.report_error(format!("Expected 'preconditions', 'postconditions', or 'invariant' but found {:?}", self.current()));
                self.synchronize();
            }
        }

        self.expect_token(&Token::RBrace, "}")?;
        let end_span = self.current_span();
        Some(VerificationBlock {
            preconditions,
            postconditions,
            invariants,
            span: Span::merge(&start_span, &end_span),
        })
    }

    fn expect_token(&mut self, expected: &Token, desc: &str) -> Option<()> {
        if self.check(expected) {
            self.advance();
            Some(())
        } else {
            self.messages.push(CompilerMessage::Error {
                span: self.current_span(),
                message: format!("Expected {} but found {:?}", desc, self.current()),
            });
            None
        }
    }

    fn expect_ident(&mut self, desc: &str) -> Option<String> {
        if let Token::Ident(name) = self.current() {
            let name = name.clone();
            self.advance();
            Some(name)
        } else {
            self.messages.push(CompilerMessage::Error {
                span: self.current_span(),
                message: format!("Expected {} but found {:?}", desc, self.current()),
            });
            None
        }
    }

    fn expect_semicolon(&mut self) {
        self.expect_token(&Token::Semicolon, ";");
    }

    fn parse_visibility_stub(&mut self) {}

    fn report_error(&mut self, message: String) {
        self.messages.push(CompilerMessage::Error {
            span: self.current_span(),
            message,
        });
    }

    fn synchronize(&mut self) {
        while !self.is_at_end() {
            match self.current() {
                Token::Semicolon | Token::RBrace | Token::Eof => {
                    self.advance();
                    break;
                }
                _ => {
                    self.advance();
                }
            }
        }
    }

    // Token stream helpers
    fn current(&self) -> &Token {
        &self.tokens.get(self.position).map(|(t, _)| t).unwrap_or(&Token::Eof)
    }

    fn current_span(&self) -> Span {
        self.tokens.get(self.position).map(|(_, s)| *s).unwrap_or_default()
    }

    fn prev_span(&self) -> Span {
        self.tokens.get(self.position.saturating_sub(1)).map(|(_, s)| *s).unwrap_or_default()
    }

    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.position += 1;
        }
        &self.tokens[self.position - 1].0
    }

    fn is_at_end(&self) -> bool {
        self.position >= self.tokens.len() || matches!(self.current(), Token::Eof)
    }

    fn check(&self, token: &Token) -> bool {
        self.current() == token
    }

    fn match_token(&mut self, token: &Token) -> bool {
        if self.check(token) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn match_any(&mut self, tokens: &[Token]) -> Option<Token> {
        for t in tokens {
            if self.check(t) {
                let result = self.current().clone();
                self.advance();
                return Some(result);
            }
        }
        None
    }

    fn peek_ident(&self) -> Option<String> {
        match self.current() {
            Token::Ident(s) => Some(s.clone()),
            _ => None,
        }
    }

    fn check_expr_start(&self) -> bool {
        matches!(self.current(),
            Token::Ident(_) | Token::Int(_) | Token::Float(_) | Token::String(_) |
            Token::Bool(_) | Token::Unit | Token::LParen | Token::LBracket | Token::If | Token::Match |
            Token::Loop | Token::While | Token::For | Token::Let | Token::Return |
            Token::Break | Token::Continue | Token::Minus | Token::Not | Token::Unsafe |
            Token::Ref | Token::Caret | Token::Linear | Token::Fn | Token::Ghost |
            Token::Async | Token::Await | Token::Spawn | Token::Perform
        )
    }
}

fn token_to_op(token: &Token) -> Option<BinaryOp> {
    match token {
        Token::Plus => Some(BinaryOp::Add),
        Token::Minus => Some(BinaryOp::Sub),
        Token::Star => Some(BinaryOp::Mul),
        Token::Slash => Some(BinaryOp::Div),
        Token::Percent => Some(BinaryOp::Mod),
        Token::Equal => Some(BinaryOp::Eq),
        Token::NotEqual => Some(BinaryOp::Ne),
        Token::Less => Some(BinaryOp::Lt),
        Token::Greater => Some(BinaryOp::Gt),
        Token::LessEqual => Some(BinaryOp::Le),
        Token::GreaterEqual => Some(BinaryOp::Ge),
        Token::And => Some(BinaryOp::And),
        Token::Or => Some(BinaryOp::Or),
        _ => None,
    }
}

trait ExprSpan {
    fn span(&self) -> Span;
}

impl ExprSpan for Expr {
    fn span(&self) -> Span {
        match self {
            Expr::Literal(_, s) => *s,
            Expr::Ident(_, s) => *s,
            Expr::Path { span, .. } => *span,
            Expr::Call { span, .. } => *span,
            Expr::MethodCall { span, .. } => *span,
            Expr::Binary { span, .. } => *span,
            Expr::Unary { span, .. } => *span,
            Expr::Block { span, .. } => *span,
            Expr::If { span, .. } => *span,
            Expr::Match { span, .. } => *span,
            Expr::Loop { span, .. } => *span,
            Expr::While { span, .. } => *span,
            Expr::For { span, .. } => *span,
            Expr::Let { span, .. } => *span,
            Expr::Assign { span, .. } => *span,
            Expr::Return { span, .. } => *span,
            Expr::Lambda { span, .. } => *span,
            Expr::StructLit { span, .. } => *span,
            Expr::FieldAccess { span, .. } => *span,
            Expr::Index { span, .. } => *span,
            Expr::TupleLit { span, .. } => *span,
            Expr::ArrayLit { span, .. } => *span,
            Expr::Perform { span, .. } => *span,
            Expr::Handle { span, .. } => *span,
            Expr::Async { span, .. } => *span,
            Expr::Await { span, .. } => *span,
            Expr::Spawn { span, .. } => *span,
            Expr::Intent { span, .. } => *span,
            Expr::AiGenerated { span, .. } => *span,
            Expr::Ghost { span, .. } => *span,
            Expr::Unsafe { span, .. } => *span,
            Expr::Error(s) => *s,
        }
    }
}

impl ExprSpan for Pattern {
    fn span(&self) -> Span {
        match self {
            Pattern::Wildcard(s) => *s,
            Pattern::Ident(_, s) => *s,
            Pattern::Tuple(_, s) => *s,
            Pattern::Struct { span, .. } => *span,
            Pattern::Enum { span, .. } => *span,
            Pattern::Literal(_, s) => *s,
            Pattern::Bind { span, .. } => *span,
        }
    }
}

/// Public parsing function
pub fn parse(tokens: &[(Token, Span)], messages: &mut Vec<CompilerMessage>) -> Result<Module, Vec<CompilerMessage>> {
    let mut parser = Parser::new(tokens, messages);
    parser.parse()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer;

    fn lex_and_parse(source: &str) -> Result<Module, Vec<CompilerMessage>> {
        let mut messages = Vec::new();
        let tokens = lexer::lex(source, &mut messages).map_err(|e| e)?;
        parse(&tokens, &mut messages)
    }

    #[test]
    fn test_parse_trait_decl() {
        let source = r#"
            trait Comparable {
                fn compare(other: Self) -> Int;
            }
        "#;
        let result = lex_and_parse(source).unwrap();
        assert_eq!(result.declarations.len(), 1);
        match &result.declarations[0] {
            Decl::Trait(t) => {
                assert_eq!(t.name, "Comparable");
                assert_eq!(t.methods.len(), 1);
                assert_eq!(t.methods[0].name, "compare");
            }
            _ => panic!("Expected trait declaration"),
        }
    }

    #[test]
    fn test_parse_impl_decl() {
        let source = r#"
            impl Comparable for Point {
                fn compare(other: Self) -> Int {
                    0
                }
            }
        "#;
        let result = lex_and_parse(source).unwrap();
        assert_eq!(result.declarations.len(), 1);
        match &result.declarations[0] {
            Decl::Impl(i) => {
                assert_eq!(i.trait_name, Some("Comparable".to_string()));
                match &i.for_type {
                    Type::Named { name, .. } => assert_eq!(name, "Point"),
                    _ => panic!("Expected named type"),
                }
                assert_eq!(i.methods.len(), 1);
            }
            _ => panic!("Expected impl declaration"),
        }
    }

    #[test]
    fn test_parse_intent_decl() {
        let source = r#"
            intent "sort a list of numbers in ascending order"
            fn sort(nums: Vec<Int>) -> Vec<Int>
                by gpt-4
        "#;
        let result = lex_and_parse(source).unwrap();
        assert_eq!(result.declarations.len(), 1);
        match &result.declarations[0] {
            Decl::Intent(i) => {
                assert_eq!(i.description, "sort a list of numbers in ascending order");
                match i.target.as_ref() {
                    Decl::Function(f) => assert_eq!(f.name, "sort"),
                    _ => panic!("Expected function declaration inside intent"),
                }
            }
            _ => panic!("Expected intent declaration"),
        }
    }

    #[test]
    fn test_parse_actor_decl() {
        let source = r#"
            actor Counter {
                state {
                    count: Int,
                }
                handle increment() {
                    self.count = self.count + 1;
                }
                handle get() -> Int {
                    self.count
                }
            }
        "#;
        let result = lex_and_parse(source).unwrap();
        assert_eq!(result.declarations.len(), 1);
        match &result.declarations[0] {
            Decl::Actor(a) => {
                assert_eq!(a.name, "Counter");
                assert_eq!(a.state.len(), 1);
                assert_eq!(a.state[0].name, "count");
                assert_eq!(a.handlers.len(), 2);
                assert_eq!(a.handlers[0].name, "increment");
                assert_eq!(a.handlers[1].name, "get");
            }
            _ => panic!("Expected actor declaration"),
        }
    }

    #[test]
    fn test_parse_import_and_const() {
        let source = r#"
            import std::io;
            import std::collections as coll;
            const MAX_SIZE: Int = 100;
        "#;
        let result = lex_and_parse(source).unwrap();
        assert_eq!(result.declarations.len(), 3);
        match &result.declarations[0] {
            Decl::Import(i) => {
                assert_eq!(i.path, vec!["std", "io"]);
                assert_eq!(i.alias, None);
            }
            _ => panic!("Expected import declaration"),
        }
        match &result.declarations[1] {
            Decl::Import(i) => {
                assert_eq!(i.path, vec!["std", "collections"]);
                assert_eq!(i.alias, Some("coll".to_string()));
            }
            _ => panic!("Expected import declaration with alias"),
        }
        match &result.declarations[2] {
            Decl::Const(c) => {
                assert_eq!(c.name, "MAX_SIZE");
                match &c.value {
                    Expr::Literal(Literal::Int(100), _) => {}
                    _ => panic!("Expected literal 100"),
                }
            }
            _ => panic!("Expected const declaration"),
        }
    }

    #[test]
    fn test_parse_verification_block() {
        let source = r#"
            fn sorted_insert(arr: Vec<Int>, x: Int) -> Vec<Int>
                verified {
                    preconditions { arr.len() > 0 }
                    postconditions { result.len() == arr.len() + 1 }
                }
            {
                arr
            }
        "#;
        let result = lex_and_parse(source).unwrap();
        assert_eq!(result.declarations.len(), 1);
        match &result.declarations[0] {
            Decl::Function(f) => {
                assert!(f.verification.is_some());
                let v = f.verification.as_ref().unwrap();
                assert_eq!(v.preconditions.len(), 1);
                assert_eq!(v.postconditions.len(), 1);
            }
            _ => panic!("Expected function with verification block"),
        }
    }

    #[test]
    fn test_parse_if_else() {
        let source = r#"
            fn max(a: Int, b: Int) -> Int {
                if a > b {
                    a
                } else {
                    b
                }
            }
        "#;
        let result = lex_and_parse(source).unwrap();
        match &result.declarations[0] {
            Decl::Function(f) => {
                match f.body.as_ref().unwrap() {
                    Expr::Block { expr: Some(final_expr), .. } => {
                        match final_expr.as_ref() {
                            Expr::If { else_branch: Some(_), .. } => {}
                            _ => panic!("Expected if with else branch"),
                        }
                    }
                    _ => panic!("Expected block with if expression"),
                }
            }
            _ => panic!("Expected function declaration"),
        }
    }

    #[test]
    fn test_parse_match() {
        let source = r#"
            fn describe(x: Option<Int>) -> String {
                match x {
                    Some(n) if n > 0 => "positive",
                    None => "none",
                    _ => "other",
                }
            }
        "#;
        let result = lex_and_parse(source).unwrap();
        match &result.declarations[0] {
            Decl::Function(f) => {
                match f.body.as_ref().unwrap() {
                    Expr::Block { expr: Some(final_expr), .. } => {
                        match final_expr.as_ref() {
                            Expr::Match { arms, .. } => {
                                assert_eq!(arms.len(), 3);
                                assert!(arms[0].guard.is_some());
                                match &arms[0].pattern {
                                    Pattern::Enum { name, variant, .. } => {
                                        assert_eq!(name, "Some");
                                        assert_eq!(variant, "n");
                                    }
                                    _ => panic!("Expected enum pattern"),
                                }
                                match &arms[2].pattern {
                                    Pattern::Wildcard(_) => {}
                                    _ => panic!("Expected wildcard pattern"),
                                }
                            }
                            _ => panic!("Expected match expression"),
                        }
                    }
                    _ => panic!("Expected block with match expression"),
                }
            }
            _ => panic!("Expected function declaration"),
        }
    }

    #[test]
    fn test_parse_tuple_and_array() {
        let source = r#"
            fn make_pair() -> (Int, Int) {
                let t = (1, 2, 3);
                let a = [1, 2, 3];
                t
            }
        "#;
        let result = lex_and_parse(source).unwrap();
        match &result.declarations[0] {
            Decl::Function(f) => {
                match f.body.as_ref().unwrap() {
                    Expr::Block { stmts, .. } => {
                        match &stmts[0] {
                            Stmt::Let { value, .. } => {
                                match value {
                                    Expr::TupleLit { elements, .. } => {
                                        assert_eq!(elements.len(), 3);
                                    }
                                    _ => panic!("Expected tuple literal"),
                                }
                            }
                            _ => panic!("Expected let statement"),
                        }
                        match &stmts[1] {
                            Stmt::Let { value, .. } => {
                                match value {
                                    Expr::ArrayLit { elements, .. } => {
                                        assert_eq!(elements.len(), 3);
                                    }
                                    _ => panic!("Expected array literal"),
                                }
                            }
                            _ => panic!("Expected let statement"),
                        }
                    }
                    _ => panic!("Expected block body"),
                }
            }
            _ => panic!("Expected function declaration"),
        }
    }

    #[test]
    fn test_parse_struct_literal_and_lambda() {
        let source = r#"
            fn demo() -> Point {
                let p = Point { x: 1, y: 2 };
                let f = fn(x: Int) -> Int { x + 1 };
                p
            }
        "#;
        let result = lex_and_parse(source).unwrap();
        match &result.declarations[0] {
            Decl::Function(f) => {
                match f.body.as_ref().unwrap() {
                    Expr::Block { stmts, .. } => {
                        match &stmts[0] {
                            Stmt::Let { value, .. } => {
                                match value {
                                    Expr::StructLit { name, fields, .. } => {
                                        assert_eq!(name, "Point");
                                        assert_eq!(fields.len(), 2);
                                    }
                                    _ => panic!("Expected struct literal"),
                                }
                            }
                            _ => panic!("Expected let statement"),
                        }
                        match &stmts[1] {
                            Stmt::Let { value, .. } => {
                                match value {
                                    Expr::Lambda { params, .. } => {
                                        assert_eq!(params.len(), 1);
                                        assert_eq!(params[0].name, "x");
                                    }
                                    _ => panic!("Expected lambda expression"),
                                }
                            }
                            _ => panic!("Expected let statement"),
                        }
                    }
                    _ => panic!("Expected block body"),
                }
            }
            _ => panic!("Expected function declaration"),
        }
    }

    #[test]
    fn test_parse_async_await_spawn_perform() {
        let source = r#"
            fn async_demo() -> Int {
                let t = async { 42 };
                let x = await t;
                let y = spawn task();
                perform IO.println("hello");
                x
            }
        "#;
        let result = lex_and_parse(source).unwrap();
        match &result.declarations[0] {
            Decl::Function(f) => {
                match f.body.as_ref().unwrap() {
                    Expr::Block { stmts, .. } => {
                        assert_eq!(stmts.len(), 5);
                    }
                    _ => panic!("Expected block body"),
                }
            }
            _ => panic!("Expected function declaration"),
        }
    }

    #[test]
    fn test_parse_for_loop() {
        let source = r#"
            fn sum(nums: Vec<Int>) -> Int {
                let total = 0;
                for n in nums {
                    total = total + n;
                }
                total
            }
        "#;
        let result = lex_and_parse(source).unwrap();
        match &result.declarations[0] {
            Decl::Function(f) => {
                match f.body.as_ref().unwrap() {
                    Expr::Block { stmts, .. } => {
                        match &stmts[1] {
                            Stmt::Expr(Expr::For { pattern, .. }) => {
                                match pattern {
                                    Pattern::Ident(name, _) => assert_eq!(name, "n"),
                                    _ => panic!("Expected ident pattern"),
                                }
                            }
                            _ => panic!("Expected for loop statement"),
                        }
                    }
                    _ => panic!("Expected block body"),
                }
            }
            _ => panic!("Expected function declaration"),
        }
    }

    #[test]
    fn test_error_recovery() {
        let source = r#"
            fn good() -> Int { 1 }
            fn bad( { 2 }
            fn also_good() -> Int { 3 }
        "#;
        let result = lex_and_parse(source);
        // Should either parse with errors or recover
        match result {
            Ok(module) => {
                assert_eq!(module.declarations.len(), 3);
            }
            Err(_) => {
                // Error case is also acceptable for malformed input
            }
        }
    }
}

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
            self.expect_token(&Token::RParen, ")")?;
            return Some(expr);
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

        self.messages.push(CompilerMessage::Error {
            span: start_span,
            message: format!("Unexpected token: {:?}", self.current()),
        });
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
        let name = self.expect_ident("pattern name")?;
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

    // Helper methods for parsing (remaining decls, etc.)
    fn parse_trait_decl(&mut self, _visibility: Visibility) -> Option<TraitDecl> { None }
    fn parse_impl_decl(&mut self) -> Option<ImplDecl> { None }
    fn parse_intent_decl(&mut self) -> Option<IntentDecl> { None }
    fn parse_actor_decl(&mut self, _visibility: Visibility) -> Option<ActorDecl> { None }
    fn parse_import_decl(&mut self) -> Option<ImportDecl> { None }
    fn parse_const_decl(&mut self, _visibility: Visibility) -> Option<ConstDecl> { None }
    fn parse_verification_block(&mut self) -> Option<VerificationBlock> { None }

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
            Token::Bool(_) | Token::Unit | Token::LParen | Token::If | Token::Match |
            Token::Loop | Token::While | Token::For | Token::Let | Token::Return |
            Token::Break | Token::Continue | Token::Minus | Token::Not | Token::Unsafe |
            Token::Ref | Token::Caret | Token::Linear | Token::Fn | Token::Ghost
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

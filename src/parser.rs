use crate::ast::{BinOp, Expr, ExprKind, Program, Stmt, StmtKind, UnaryOp, Value};
use crate::error::{Diagnostic, Span};
use crate::lexer::{SpannedToken, Token};

pub struct Parser {
    tokens: Vec<SpannedToken>,
    pos: usize,
    eof_span: Span,
}

impl Parser {
    pub fn new(tokens: Vec<SpannedToken>, src_len: usize) -> Self {
        Self {
            tokens,
            pos: 0,
            eof_span: src_len..src_len,
        }
    }

    pub fn parse(&mut self) -> Result<Program, Diagnostic> {
        let mut stmts = Vec::new();
        while !self.is_at_end() {
            stmts.push(self.parse_stmt()?);
        }
        Ok(Program { stmts })
    }

    fn parse_stmt(&mut self) -> Result<Stmt, Diagnostic> {
        let tok = self.peek().cloned();
        match tok.as_ref().map(|t| &t.token) {
            Some(Token::LetHimCook) => self.parse_let(),
            Some(Token::VibeCheck) => self.parse_if(),
            Some(Token::HoldUp) => self.parse_while(),
            Some(Token::Cook) => self.parse_fn_decl(),
            Some(Token::Serve) => self.parse_serve(),
            Some(Token::Yapping) => self.parse_yapping(),
            Some(Token::AbsoluteCinema) => {
                let t = self.advance().unwrap();
                Ok(Stmt {
                    kind: StmtKind::AbsoluteCinema,
                    span: t.span,
                })
            }
            _ => {
                let expr = self.parse_expr()?;
                let span = expr.span.clone();
                Ok(Stmt {
                    kind: StmtKind::Expr(expr),
                    span,
                })
            }
        }
    }

    fn parse_let(&mut self) -> Result<Stmt, Diagnostic> {
        let start = self.advance().unwrap().span.start;
        let (name, _) = self.expect_ident("expected variable name after `let him cook`")?;
        self.expect(&Token::Eq, "expected `=` after variable name")?;
        let value = self.parse_expr()?;
        let end = value.span.end;
        Ok(Stmt {
            kind: StmtKind::Let { name, value },
            span: start..end,
        })
    }

    fn parse_if(&mut self) -> Result<Stmt, Diagnostic> {
        let start = self.advance().unwrap().span.start;
        let cond = self.parse_expr()?;
        let (then_block, mut end) = self.parse_block()?;

        // handle `ngl vibe check` without needing a separate elseif keyword
        let else_block = if self.match_token(&Token::Ngl) {
            if matches!(self.peek_token(), Some(Token::VibeCheck)) {
                let elif = self.parse_if()?;
                end = elif.span.end;
                Some(vec![elif])
            } else {
                let (block, block_end) = self.parse_block()?;
                end = block_end;
                Some(block)
            }
        } else {
            None
        };

        Ok(Stmt {
            kind: StmtKind::If {
                cond,
                then_block,
                else_block,
            },
            span: start..end,
        })
    }

    fn parse_while(&mut self) -> Result<Stmt, Diagnostic> {
        let start = self.advance().unwrap().span.start;
        let cond = self.parse_expr()?;
        let (body, end) = self.parse_block()?;
        Ok(Stmt {
            kind: StmtKind::While { cond, body },
            span: start..end,
        })
    }

    fn parse_fn_decl(&mut self) -> Result<Stmt, Diagnostic> {
        let start = self.advance().unwrap().span.start;
        let (name, _) = self.expect_ident("expected function name after `cook`")?;
        self.expect(&Token::LParen, "expected `(` after function name")?;

        let mut params = Vec::new();
        if !matches!(self.peek_token(), Some(Token::RParen)) {
            loop {
                let (param, _) = self.expect_ident("expected parameter name")?;
                params.push(param);
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
        }
        self.expect(&Token::RParen, "expected `)` after parameters")?;

        let (body, end) = self.parse_block()?;
        Ok(Stmt {
            kind: StmtKind::FnDecl { name, params, body },
            span: start..end,
        })
    }

    fn parse_serve(&mut self) -> Result<Stmt, Diagnostic> {
        let start_span = self.advance().unwrap().span;
        // no semicolons in this language, so peek ahead to guess if `serve` has a value
        let has_expr = !matches!(
            self.peek_token(),
            None | Some(
                Token::RBrace
                    | Token::LetHimCook
                    | Token::VibeCheck
                    | Token::Ngl
                    | Token::HoldUp
                    | Token::Cook
                    | Token::Serve
                    | Token::Yapping
                    | Token::AbsoluteCinema
            )
        );

        if has_expr {
            let expr = self.parse_expr()?;
            let end = expr.span.end;
            Ok(Stmt {
                kind: StmtKind::Serve(Some(expr)),
                span: start_span.start..end,
            })
        } else {
            Ok(Stmt {
                kind: StmtKind::Serve(None),
                span: start_span,
            })
        }
    }

    fn parse_yapping(&mut self) -> Result<Stmt, Diagnostic> {
        let start = self.advance().unwrap().span.start;
        self.expect(&Token::LParen, "expected `(` after `yapping`")?;
        let expr = self.parse_expr()?;
        let end = self
            .expect(&Token::RParen, "expected `)` after `yapping` argument")?
            .end;
        Ok(Stmt {
            kind: StmtKind::Yapping(expr),
            span: start..end,
        })
    }

    fn parse_block(&mut self) -> Result<(Vec<Stmt>, usize), Diagnostic> {
        self.expect(&Token::LBrace, "expected `{` to start block")?;
        let mut stmts = Vec::new();
        while !matches!(self.peek_token(), Some(Token::RBrace) | None) {
            stmts.push(self.parse_stmt()?);
        }
        let end = self
            .expect(&Token::RBrace, "expected `}` to close block")?
            .end;
        Ok((stmts, end))
    }

    fn parse_expr(&mut self) -> Result<Expr, Diagnostic> {
        self.parse_equality()
    }

    fn parse_equality(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_comparison()?;
        while let Some(op) = match self.peek_token() {
            Some(Token::EqEq) => Some(BinOp::Eq),
            Some(Token::BangEq) => Some(BinOp::Ne),
            _ => None,
        } {
            self.advance();
            let right = self.parse_comparison()?;
            let span = expr.span.start..right.span.end;
            expr = Expr {
                kind: ExprKind::Binary {
                    left: Box::new(expr),
                    op,
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(expr)
    }

    fn parse_comparison(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_term()?;
        while let Some(op) = match self.peek_token() {
            Some(Token::Lt) => Some(BinOp::Lt),
            Some(Token::Le) => Some(BinOp::Le),
            Some(Token::Gt) => Some(BinOp::Gt),
            Some(Token::Ge) => Some(BinOp::Ge),
            _ => None,
        } {
            self.advance();
            let right = self.parse_term()?;
            let span = expr.span.start..right.span.end;
            expr = Expr {
                kind: ExprKind::Binary {
                    left: Box::new(expr),
                    op,
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(expr)
    }

    fn parse_term(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_factor()?;
        while let Some(op) = match self.peek_token() {
            Some(Token::Plus) => Some(BinOp::Add),
            Some(Token::Minus) => Some(BinOp::Sub),
            _ => None,
        } {
            self.advance();
            let right = self.parse_factor()?;
            let span = expr.span.start..right.span.end;
            expr = Expr {
                kind: ExprKind::Binary {
                    left: Box::new(expr),
                    op,
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(expr)
    }

    fn parse_factor(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_unary()?;
        while let Some(op) = match self.peek_token() {
            Some(Token::Star) => Some(BinOp::Mul),
            Some(Token::Slash) => Some(BinOp::Div),
            Some(Token::Percent) => Some(BinOp::Mod),
            _ => None,
        } {
            self.advance();
            let right = self.parse_unary()?;
            let span = expr.span.start..right.span.end;
            expr = Expr {
                kind: ExprKind::Binary {
                    left: Box::new(expr),
                    op,
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<Expr, Diagnostic> {
        if let Some(op) = match self.peek_token() {
            Some(Token::Minus) => Some(UnaryOp::Neg),
            Some(Token::Bang) => Some(UnaryOp::Not),
            _ => None,
        } {
            let start = self.advance().unwrap().span.start;
            let expr = self.parse_unary()?;
            let end = expr.span.end;
            return Ok(Expr {
                kind: ExprKind::Unary {
                    op,
                    expr: Box::new(expr),
                },
                span: start..end,
            });
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, Diagnostic> {
        let tok = self.advance().ok_or_else(|| {
            Diagnostic::new(
                "unexpected end of file",
                self.eof_span.clone(),
                "expected an expression here",
            )
        })?;

        match tok.token {
            Token::Int(n) => Ok(Expr {
                kind: ExprKind::Literal(Value::Int(n)),
                span: tok.span,
            }),
            Token::Str(s) => Ok(Expr {
                kind: ExprKind::Literal(Value::Str(s)),
                span: tok.span,
            }),
            Token::NoCap => Ok(Expr {
                kind: ExprKind::Literal(Value::Bool(true)),
                span: tok.span,
            }),
            Token::Cap => Ok(Expr {
                kind: ExprKind::Literal(Value::Bool(false)),
                span: tok.span,
            }),
            Token::Ghosted => Ok(Expr {
                kind: ExprKind::Literal(Value::Null),
                span: tok.span,
            }),
            Token::Ident(name) => {
                if self.match_token(&Token::LParen) {
                    let mut args = Vec::new();
                    if !matches!(self.peek_token(), Some(Token::RParen)) {
                        loop {
                            args.push(self.parse_expr()?);
                            if !self.match_token(&Token::Comma) {
                                break;
                            }
                        }
                    }
                    let end = self
                        .expect(&Token::RParen, "expected `)` after function arguments")?
                        .end;
                    Ok(Expr {
                        kind: ExprKind::Call { callee: name, args },
                        span: tok.span.start..end,
                    })
                } else {
                    Ok(Expr {
                        kind: ExprKind::Var(name),
                        span: tok.span,
                    })
                }
            }
            Token::LParen => {
                let expr = self.parse_expr()?;
                let end = self
                    .expect(&Token::RParen, "expected `)` after expression")?
                    .end;
                Ok(Expr {
                    kind: expr.kind,
                    span: tok.span.start..end,
                })
            }
            other => Err(Diagnostic::new(
                format!("ratio + L: unexpected `{other}`"),
                tok.span,
                "expected an expression here, not whatever this is",
            )),
        }
    }

    fn is_at_end(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    fn peek(&self) -> Option<&SpannedToken> {
        self.tokens.get(self.pos)
    }

    fn peek_token(&self) -> Option<&Token> {
        self.peek().map(|t| &t.token)
    }

    fn advance(&mut self) -> Option<SpannedToken> {
        if self.pos < self.tokens.len() {
            let tok = self.tokens[self.pos].clone();
            self.pos += 1;
            Some(tok)
        } else {
            None
        }
    }

    fn match_token(&mut self, expected: &Token) -> bool {
        if self.peek_token() == Some(expected) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    // consume an exact token or roast the user with what we actually saw
    fn expect(&mut self, expected: &Token, msg: &str) -> Result<Span, Diagnostic> {
        match self.advance() {
            Some(tok) if &tok.token == expected => Ok(tok.span),
            Some(tok) => Err(Diagnostic::new(
                msg,
                tok.span,
                format!("found `{}` instead of `{expected}`", tok.token),
            )),
            None => Err(Diagnostic::new(
                msg,
                self.eof_span.clone(),
                format!("reached end of file before `{expected}`"),
            )),
        }
    }

    // consume an identifier or explain why a keyword/literal doesn't fly here
    fn expect_ident(&mut self, msg: &str) -> Result<(String, Span), Diagnostic> {
        match self.advance() {
            Some(SpannedToken {
                token: Token::Ident(name),
                span,
            }) => Ok((name, span)),
            Some(tok) => Err(Diagnostic::new(
                msg,
                tok.span,
                format!("found `{}` instead of an identifier", tok.token),
            )),
            None => Err(Diagnostic::new(
                msg,
                self.eof_span.clone(),
                "reached end of file",
            )),
        }
    }
}

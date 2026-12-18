use std::collections::HashMap;
use std::process;

use crate::ast::{BinOp, Expr, ExprKind, Program, Stmt, StmtKind, UnaryOp, Value};
use crate::error::{Diagnostic, Span};

const MAX_RECURSION_DEPTH: usize = 512;

#[derive(Debug, Clone)]
struct Function {
    params: Vec<String>,
    body: Vec<Stmt>,
}

enum ControlFlow {
    None,
    Return(Value),
}

pub struct Interpreter {
    scopes: Vec<HashMap<String, Value>>,
    functions: HashMap<String, Function>,
    depth: usize,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            functions: HashMap::new(),
            depth: 0,
        }
    }

    pub fn run(&mut self, program: &Program) -> Result<(), Diagnostic> {
        for stmt in &program.stmts {
            if let ControlFlow::Return(_) = self.exec_stmt(stmt)? {
                return Err(Diagnostic::new(
                    "cannot `serve` outside of a function",
                    stmt.span.clone(),
                    "not inside a `cook` block",
                ));
            }
        }
        Ok(())
    }

    fn exec_block(&mut self, stmts: &[Stmt]) -> Result<ControlFlow, Diagnostic> {
        self.scopes.push(HashMap::new());
        let result = (|| {
            for stmt in stmts {
                if let ControlFlow::Return(val) = self.exec_stmt(stmt)? {
                    return Ok(ControlFlow::Return(val));
                }
            }
            Ok(ControlFlow::None)
        })();
        self.scopes.pop();
        result
    }

    fn exec_stmt(&mut self, stmt: &Stmt) -> Result<ControlFlow, Diagnostic> {
        match &stmt.kind {
            StmtKind::Let { name, value } => {
                let val = self.eval_expr(value)?;
                self.set_var(name, val);
                Ok(ControlFlow::None)
            }
            StmtKind::If {
                cond,
                then_block,
                else_block,
            } => {
                if self.eval_expr(cond)?.is_truthy() {
                    self.exec_block(then_block)
                } else if let Some(else_stmts) = else_block {
                    self.exec_block(else_stmts)
                } else {
                    Ok(ControlFlow::None)
                }
            }
            StmtKind::While { cond, body } => {
                while self.eval_expr(cond)?.is_truthy() {
                    if let ControlFlow::Return(val) = self.exec_block(body)? {
                        return Ok(ControlFlow::Return(val));
                    }
                }
                Ok(ControlFlow::None)
            }
            StmtKind::FnDecl { name, params, body } => {
                self.functions.insert(
                    name.clone(),
                    Function {
                        params: params.clone(),
                        body: body.clone(),
                    },
                );
                Ok(ControlFlow::None)
            }
            StmtKind::Serve(expr) => {
                let val = match expr {
                    Some(e) => self.eval_expr(e)?,
                    None => Value::Null,
                };
                // unwind the call stack cleanly when hitting 'serve'
                Ok(ControlFlow::Return(val))
            }
            StmtKind::Yapping(expr) => {
                let val = self.eval_expr(expr)?;
                println!("{val}");
                Ok(ControlFlow::None)
            }
            StmtKind::AbsoluteCinema => {
                println!("[Process exited with 0 — absolute cinema]");
                process::exit(0);
            }
            StmtKind::Expr(expr) => {
                self.eval_expr(expr)?;
                Ok(ControlFlow::None)
            }
        }
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, Diagnostic> {
        match &expr.kind {
            ExprKind::Literal(v) => Ok(v.clone()),
            ExprKind::Var(name) => self.get_var(name, &expr.span),
            ExprKind::Unary { op, expr: inner } => {
                let val = self.eval_expr(inner)?;
                match op {
                    UnaryOp::Neg => match val {
                        Value::Int(n) => Ok(Value::Int(-n)),
                        other => Err(Diagnostic::new(
                            format!("caught in 4k: cannot negate `{}`", other.type_name()),
                            expr.span.clone(),
                            "bro thought this was an integer",
                        )),
                    },
                    UnaryOp::Not => Ok(Value::Bool(!val.is_truthy())),
                }
            }
            ExprKind::Binary { left, op, right } => {
                let lval = self.eval_expr(left)?;
                let rval = self.eval_expr(right)?;
                self.eval_binary(lval, *op, rval, &expr.span)
            }
            ExprKind::Call { callee, args } => self.call_fn(callee, args, &expr.span),
        }
    }

    fn eval_binary(
        &self,
        left: Value,
        op: BinOp,
        right: Value,
        span: &Span,
    ) -> Result<Value, Diagnostic> {
        match op {
            BinOp::Eq => Ok(Value::Bool(left == right)),
            BinOp::Ne => Ok(Value::Bool(left != right)),
            BinOp::Add => match (left, right) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a.wrapping_add(b))),
                (Value::Str(a), Value::Str(b)) => Ok(Value::Str(format!("{a}{b}"))),
                (Value::Str(a), b) => Ok(Value::Str(format!("{a}{b}"))),
                (a, Value::Str(b)) => Ok(Value::Str(format!("{a}{b}"))),
                (l, r) => Err(Diagnostic::new(
                    format!("cannot add `{}` and `{}`", l.type_name(), r.type_name()),
                    span.clone(),
                    "incompatible types for `+`",
                )),
            },
            BinOp::Sub => int_op(left, right, span, "-", |a, b| {
                Ok(Value::Int(a.wrapping_sub(b)))
            }),
            BinOp::Mul => int_op(left, right, span, "*", |a, b| {
                Ok(Value::Int(a.wrapping_mul(b)))
            }),
            BinOp::Div => int_op(left, right, span, "/", |a, b| {
                if b == 0 {
                    Err(Diagnostic::new(
                        "bro really tried to divide by 0",
                        span.clone(),
                        "math ain't mathing, cannot divide by 0",
                    ))
                } else {
                    Ok(Value::Int(a / b))
                }
            }),
            BinOp::Mod => int_op(left, right, span, "%", |a, b| {
                if b == 0 {
                    Err(Diagnostic::new(
                        "bro really tried to modulo by 0",
                        span.clone(),
                        "zero rizz: cannot mod by 0",
                    ))
                } else {
                    Ok(Value::Int(a % b))
                }
            }),
            BinOp::Lt => int_op(left, right, span, "<", |a, b| Ok(Value::Bool(a < b))),
            BinOp::Le => int_op(left, right, span, "<=", |a, b| Ok(Value::Bool(a <= b))),
            BinOp::Gt => int_op(left, right, span, ">", |a, b| Ok(Value::Bool(a > b))),
            BinOp::Ge => int_op(left, right, span, ">=", |a, b| Ok(Value::Bool(a >= b))),
        }
    }

    fn call_fn(&mut self, callee: &str, args: &[Expr], span: &Span) -> Result<Value, Diagnostic> {
        let func = self.functions.get(callee).cloned().ok_or_else(|| {
            Diagnostic::new(
                format!("undefined function `{callee}`"),
                span.clone(),
                "nobody cooked this function",
            )
        })?;

        if args.len() != func.params.len() {
            return Err(Diagnostic::new(
                format!(
                    "delulu: `{callee}` expects {} argument(s), got {}",
                    func.params.len(),
                    args.len()
                ),
                span.clone(),
                "wrong number of arguments, be fr",
            ));
        }

        if self.depth >= MAX_RECURSION_DEPTH {
            // if they nest 512 functions deep that's on them
            return Err(Diagnostic::new(
                "negative aura: stack overflow (max recursion depth reached)",
                span.clone(),
                "bro cooked too close to the sun",
            ));
        }

        let mut evaluated_args = Vec::with_capacity(args.len());
        for arg in args {
            evaluated_args.push(self.eval_expr(arg)?);
        }

        self.depth += 1;
        let mut fn_scope = HashMap::new();
        for (param, val) in func.params.into_iter().zip(evaluated_args) {
            fn_scope.insert(param, val);
        }
        self.scopes.push(fn_scope);

        let result = (|| {
            for stmt in &func.body {
                if let ControlFlow::Return(val) = self.exec_stmt(stmt)? {
                    return Ok(val);
                }
            }
            Ok(Value::Null)
        })();

        self.scopes.pop();
        self.depth -= 1;
        result
    }

    fn set_var(&mut self, name: &str, val: Value) {
        // walk scopes inside-out so `let him cook` mutates existing vars if they exist
        for scope in self.scopes.iter_mut().rev() {
            if scope.contains_key(name) {
                scope.insert(name.to_string(), val);
                return;
            }
        }
        if let Some(current) = self.scopes.last_mut() {
            current.insert(name.to_string(), val);
        }
    }

    fn get_var(&self, name: &str, span: &Span) -> Result<Value, Diagnostic> {
        for scope in self.scopes.iter().rev() {
            if let Some(val) = scope.get(name) {
                return Ok(val.clone());
            }
        }
        Err(Diagnostic::new(
            format!("who let bro cook?! undefined variable `{name}`"),
            span.clone(),
            "not declared in this scope, straight up ghosted",
        ))
    }
}

fn int_op(
    left: Value,
    right: Value,
    span: &Span,
    op_str: &str,
    f: impl FnOnce(i64, i64) -> Result<Value, Diagnostic>,
) -> Result<Value, Diagnostic> {
    match (left, right) {
        (Value::Int(a), Value::Int(b)) => f(a, b),
        (l, r) => Err(Diagnostic::new(
            format!(
                "cannot apply `{op_str}` to `{}` and `{}`",
                l.type_name(),
                r.type_name()
            ),
            span.clone(),
            "expected integers",
        )),
    }
}

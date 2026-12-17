//! Typed straight-line LIR, lowering and validation.
use lamesh_parser::{BinOp, Expr, Program as Ast, Stmt, Type};
use lamesh_source::{Diagnostic, Span};
use std::collections::HashMap;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operand {
    String(String),
    Integer(i64),
    Bool(bool),
    Local(usize),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Instruction {
    Store(usize, Operand),
    Binary {
        dst: usize,
        op: BinOp,
        left: Operand,
        right: Operand,
        span: Span,
    },
    Print(Operand),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub locals: usize,
    pub instructions: Vec<Instruction>,
}
fn binary_type(op: BinOp, left: Type, right: Type) -> Option<Type> {
    match op {
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div
            if left == Type::I64 && right == Type::I64 =>
        {
            Some(Type::I64)
        }
        BinOp::Less if left == Type::I64 && right == Type::I64 => Some(Type::Bool),
        BinOp::Equal if left == right => Some(Type::Bool),
        _ => None,
    }
}
struct Lower {
    names: HashMap<String, (usize, Type)>,
    instructions: Vec<Instruction>,
    locals: usize,
}
impl Lower {
    fn expr(&mut self, e: &Expr) -> Result<(Operand, Type), Diagnostic> {
        match e {
            Expr::String(s, _) => Ok((Operand::String(s.clone()), Type::String)),
            Expr::Integer(n, _) => Ok((Operand::Integer(*n), Type::I64)),
            Expr::Bool(b, _) => Ok((Operand::Bool(*b), Type::Bool)),
            Expr::Name(n, span) => self
                .names
                .get(n)
                .map(|(i, t)| (Operand::Local(*i), *t))
                .ok_or_else(|| Diagnostic::new("E0200", format!("unknown name {n}"), *span)),
            Expr::Binary(l, op, r, span) => {
                let (left, lt) = self.expr(l)?;
                let (right, rt) = self.expr(r)?;
                let ty = binary_type(*op, lt, rt).ok_or_else(|| {
                    Diagnostic::new(
                        "E0203",
                        format!("invalid operands {lt:?} and {rt:?} for {op:?}"),
                        *span,
                    )
                })?;
                let dst = self.locals;
                self.locals += 1;
                self.instructions.push(Instruction::Binary {
                    dst,
                    op: *op,
                    left,
                    right,
                    span: *span,
                });
                Ok((Operand::Local(dst), ty))
            }
        }
    }
}
/// Resolve names, check types, and lower to validated LIR.
pub fn lower(ast: &Ast) -> Result<Program, Diagnostic> {
    let mut lower = Lower {
        names: HashMap::new(),
        instructions: Vec::new(),
        locals: 0,
    };
    for stmt in &ast.statements {
        match stmt {
            Stmt::Let {
                name,
                span,
                ty,
                value,
            } => {
                if lower.names.contains_key(name) {
                    return Err(Diagnostic::new(
                        "E0202",
                        format!("duplicate binding {name}"),
                        *span,
                    ));
                }
                let (op, actual) = lower.expr(value)?;
                if *ty != actual {
                    return Err(Diagnostic::new(
                        "E0203",
                        format!("expected {ty:?}, found {actual:?}"),
                        value.span(),
                    ));
                }
                let i = lower.locals;
                lower.locals += 1;
                lower.names.insert(name.clone(), (i, *ty));
                lower.instructions.push(Instruction::Store(i, op));
            }
            Stmt::Print(e) => {
                let (op, _) = lower.expr(e)?;
                lower.instructions.push(Instruction::Print(op));
            }
        }
    }
    let p = Program {
        locals: lower.locals,
        instructions: lower.instructions,
    };
    validate(&p)?;
    Ok(p)
}
fn invalid() -> Diagnostic {
    Diagnostic::new(
        "E0400",
        "invalid LIR: local or operand type",
        Span { start: 0, end: 0 },
    )
}
fn operand_type(op: &Operand, locals: &[Option<Type>]) -> Result<Type, Diagnostic> {
    match op {
        Operand::String(_) => Ok(Type::String),
        Operand::Integer(_) => Ok(Type::I64),
        Operand::Bool(_) => Ok(Type::Bool),
        Operand::Local(i) => locals.get(*i).copied().flatten().ok_or_else(invalid),
    }
}
fn write_local(locals: &mut [Option<Type>], i: usize, ty: Type) -> Result<(), Diagnostic> {
    let slot = locals.get_mut(i).ok_or_else(invalid)?;
    if slot.is_some_and(|old| old != ty) {
        return Err(invalid());
    }
    *slot = Some(ty);
    Ok(())
}
/// Reject invalid reads, writes, and type combinations before execution.
pub fn validate(p: &Program) -> Result<(), Diagnostic> {
    let mut locals = vec![None; p.locals];
    for ins in &p.instructions {
        match ins {
            Instruction::Store(i, op) => {
                let ty = operand_type(op, &locals)?;
                write_local(&mut locals, *i, ty)?
            }
            Instruction::Binary {
                dst,
                op,
                left,
                right,
                ..
            } => {
                let lt = operand_type(left, &locals)?;
                let rt = operand_type(right, &locals)?;
                let ty = binary_type(*op, lt, rt).ok_or_else(invalid)?;
                write_local(&mut locals, *dst, ty)?
            }
            Instruction::Print(op) => {
                operand_type(op, &locals)?;
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_out_of_range_destination() {
        let p = Program {
            locals: 0,
            instructions: vec![Instruction::Store(0, Operand::String("x".into()))],
        };
        assert_eq!(validate(&p).unwrap_err().code, "E0400");
    }
}

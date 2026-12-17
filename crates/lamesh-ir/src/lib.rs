//! Typed control-flow LIR, lowering and validation.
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
    BranchFalse {
        condition: Operand,
        target: usize,
    },
    Jump(usize),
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
    names: HashMap<String, (usize, Type, bool)>,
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
                .map(|(i, t, _)| (Operand::Local(*i), *t))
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
    fn statements(&mut self, statements: &[Stmt]) -> Result<(), Diagnostic> {
        for stmt in statements {
            match stmt {
                Stmt::Let {
                    name,
                    span,
                    mutable,
                    ty,
                    value,
                } => {
                    if self.names.contains_key(name) {
                        return Err(Diagnostic::new(
                            "E0202",
                            format!("duplicate binding {name}"),
                            *span,
                        ));
                    }
                    let (op, actual) = self.expr(value)?;
                    if *ty != actual {
                        return Err(Diagnostic::new(
                            "E0203",
                            format!("expected {ty:?}, found {actual:?}"),
                            value.span(),
                        ));
                    }
                    let i = self.locals;
                    self.locals += 1;
                    self.names.insert(name.clone(), (i, *ty, *mutable));
                    self.instructions.push(Instruction::Store(i, op));
                }
                Stmt::Assign { name, span, value } => {
                    let (index, ty, mutable) = *self.names.get(name).ok_or_else(|| {
                        Diagnostic::new("E0200", format!("unknown name {name}"), *span)
                    })?;
                    if !mutable {
                        return Err(Diagnostic::new(
                            "E0204",
                            "cannot assign to an immutable binding",
                            *span,
                        ));
                    }
                    let (operand, actual) = self.expr(value)?;
                    if ty != actual {
                        return Err(Diagnostic::new(
                            "E0203",
                            format!("expected {ty:?}, found {actual:?}"),
                            value.span(),
                        ));
                    }
                    self.instructions.push(Instruction::Store(index, operand));
                }
                Stmt::While { condition, body } => {
                    let start = self.instructions.len();
                    let (operand, ty) = self.expr(condition)?;
                    if ty != Type::Bool {
                        return Err(Diagnostic::new(
                            "E0203",
                            "while condition must be Bool",
                            condition.span(),
                        ));
                    }
                    let branch = self.instructions.len();
                    self.instructions.push(Instruction::BranchFalse {
                        condition: operand,
                        target: 0,
                    });
                    let outer_names = self.names.clone();
                    self.statements(body)?;
                    self.names = outer_names;
                    self.instructions.push(Instruction::Jump(start));
                    let end = self.instructions.len();
                    if let Instruction::BranchFalse { target, .. } = &mut self.instructions[branch]
                    {
                        *target = end;
                    }
                }
                Stmt::Print(e) => {
                    let (op, _) = self.expr(e)?;
                    self.instructions.push(Instruction::Print(op));
                }
                Stmt::If {
                    condition,
                    then_block,
                    else_block,
                } => {
                    let (op, ty) = self.expr(condition)?;
                    if ty != Type::Bool {
                        return Err(Diagnostic::new(
                            "E0203",
                            "if condition must be Bool",
                            condition.span(),
                        ));
                    }
                    let branch = self.instructions.len();
                    self.instructions.push(Instruction::BranchFalse {
                        condition: op,
                        target: 0,
                    });
                    let outer_names = self.names.clone();
                    self.statements(then_block)?;
                    self.names = outer_names.clone();
                    let jump = self.instructions.len();
                    self.instructions.push(Instruction::Jump(0));
                    let else_start = self.instructions.len();
                    self.statements(else_block)?;
                    self.names = outer_names;
                    let end = self.instructions.len();
                    if let Instruction::BranchFalse { target, .. } = &mut self.instructions[branch]
                    {
                        *target = else_start;
                    }
                    self.instructions[jump] = Instruction::Jump(end);
                }
            }
        }
        Ok(())
    }
}
/// Resolve names, check types, and lower to validated LIR.
pub fn lower(ast: &Ast) -> Result<Program, Diagnostic> {
    let mut lower = Lower {
        names: HashMap::new(),
        instructions: Vec::new(),
        locals: 0,
    };
    lower.statements(&ast.statements)?;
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
    let len = p.instructions.len();
    let mut states: Vec<Option<Vec<Option<Type>>>> = vec![None; len + 1];
    states[0] = Some(vec![None; p.locals]);
    let mut queue = std::collections::VecDeque::from([0]);
    while let Some(pc) = queue.pop_front() {
        if pc == len {
            continue;
        }
        let mut locals = states[pc].clone().ok_or_else(invalid)?;
        let mut successors = vec![pc + 1];
        match &p.instructions[pc] {
            Instruction::Store(i, op) => {
                let ty = operand_type(op, &locals)?;
                write_local(&mut locals, *i, ty)?;
            }
            Instruction::Binary {
                dst,
                op,
                left,
                right,
                ..
            } => {
                let ty = binary_type(
                    *op,
                    operand_type(left, &locals)?,
                    operand_type(right, &locals)?,
                )
                .ok_or_else(invalid)?;
                write_local(&mut locals, *dst, ty)?;
            }
            Instruction::Print(op) => {
                operand_type(op, &locals)?;
            }
            Instruction::BranchFalse { condition, target } => {
                if operand_type(condition, &locals)? != Type::Bool || *target > len {
                    return Err(invalid());
                }
                successors.push(*target);
            }
            Instruction::Jump(target) => {
                if *target > len {
                    return Err(invalid());
                }
                successors = vec![*target];
            }
        }
        for next in successors {
            let changed = if let Some(existing) = &mut states[next] {
                let mut changed = false;
                for (current, incoming) in existing.iter_mut().zip(&locals) {
                    if current.is_some() && *current != *incoming {
                        *current = None;
                        changed = true;
                    }
                }
                changed
            } else {
                states[next] = Some(locals.clone());
                true
            };
            if changed {
                queue.push_back(next);
            }
        }
    }
    if states[..len].iter().any(Option::is_none) {
        return Err(invalid());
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

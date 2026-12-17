//! Typed linear IR for the initial straight-line subset.
use lamesh_parser::{Expr, Program as Ast, Stmt};
use lamesh_source::{Diagnostic, Span};
use std::collections::HashMap;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operand {
    String(String),
    Local(usize),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Instruction {
    Store(usize, Operand),
    Print(Operand),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub locals: usize,
    pub instructions: Vec<Instruction>,
}
fn operand(e: &Expr, names: &HashMap<String, usize>) -> Result<Operand, Diagnostic> {
    match e {
        Expr::String(s, _) => Ok(Operand::String(s.clone())),
        Expr::Name(n, span) => names
            .get(n)
            .copied()
            .map(Operand::Local)
            .ok_or_else(|| Diagnostic::new("E0200", format!("unknown name {n}"), *span)),
    }
}
/// Resolve names and lower the statically typed string subset to LIR.
pub fn lower(ast: &Ast) -> Result<Program, Diagnostic> {
    let mut names = HashMap::new();
    let mut instructions = Vec::new();
    for stmt in &ast.statements {
        match stmt {
            Stmt::Let { name, span, value } => {
                if names.contains_key(name) {
                    return Err(Diagnostic::new(
                        "E0202",
                        format!("duplicate binding {name}"),
                        *span,
                    ));
                }
                let value = operand(value, &names)?;
                let index = names.len();
                names.insert(name.clone(), index);
                instructions.push(Instruction::Store(index, value));
            }
            Stmt::Print(e) => instructions.push(Instruction::Print(operand(e, &names)?)),
        }
    }
    let p = Program {
        locals: names.len(),
        instructions,
    };
    validate(&p)?;
    Ok(p)
}
/// Reject out-of-range or uninitialized local reads before execution.
pub fn validate(p: &Program) -> Result<(), Diagnostic> {
    let mut initialized = vec![false; p.locals];
    for ins in &p.instructions {
        let (dst, op) = match ins {
            Instruction::Store(i, o) => (Some(*i), o),
            Instruction::Print(o) => (None, o),
        };
        if let Operand::Local(i) = op {
            if !initialized.get(*i).copied().unwrap_or(false) {
                return Err(Diagnostic::new(
                    "E0400",
                    "invalid LIR local read",
                    Span { start: 0, end: 0 },
                ));
            }
        }
        if let Some(i) = dst {
            let x = initialized.get_mut(i).ok_or_else(|| {
                Diagnostic::new(
                    "E0400",
                    "invalid LIR local write",
                    Span { start: 0, end: 0 },
                )
            })?;
            *x = true;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_out_of_range_destination() {
        let program = Program {
            locals: 0,
            instructions: vec![Instruction::Store(0, Operand::String("x".into()))],
        };
        assert_eq!(validate(&program).unwrap_err().code, "E0400");
    }
}

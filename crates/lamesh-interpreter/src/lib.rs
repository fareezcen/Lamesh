//! Interpreter for validated LIR.
use lamesh_ir::{self as ir, Instruction, Operand, Program};
use lamesh_parser::BinOp;
use lamesh_source::{Diagnostic, Span};
#[derive(Clone, Debug, PartialEq, Eq)]
enum Value {
    String(String),
    Integer(i64),
    Bool(bool),
}
fn value(op: &Operand, locals: &[Option<Value>]) -> Value {
    match op {
        Operand::String(s) => Value::String(s.clone()),
        Operand::Integer(i) => Value::Integer(*i),
        Operand::Bool(b) => Value::Bool(*b),
        Operand::Local(i) => locals[*i]
            .clone()
            .expect("LIR validation guarantees initialized locals"),
    }
}
fn binary(op: BinOp, left: Value, right: Value, span: Span) -> Result<Value, Diagnostic> {
    if op == BinOp::Equal {
        return Ok(Value::Bool(left == right));
    }
    if let (Value::Integer(a), Value::Integer(b)) = (left, right) {
        if op == BinOp::Less {
            return Ok(Value::Bool(a < b));
        }
        if op == BinOp::Div && b == 0 {
            return Err(Diagnostic::new("E0501", "division by zero", span));
        }
        let n = match op {
            BinOp::Add => a.checked_add(b),
            BinOp::Sub => a.checked_sub(b),
            BinOp::Mul => a.checked_mul(b),
            BinOp::Div => a.checked_div(b),
            _ => unreachable!("validated operator"),
        };
        return n
            .map(Value::Integer)
            .ok_or_else(|| Diagnostic::new("E0500", "I64 arithmetic overflow", span));
    }
    unreachable!("LIR validation guarantees operand types")
}
/// Validate and execute LIR, collecting print output.
pub fn execute(program: &Program) -> Result<String, Diagnostic> {
    ir::validate(program)?;
    let mut locals = vec![None; program.locals];
    let mut output = String::new();
    let mut pc = 0;
    while pc < program.instructions.len() {
        let ins = &program.instructions[pc];
        match ins {
            Instruction::Store(i, op) => locals[*i] = Some(value(op, &locals)),
            Instruction::Binary {
                dst,
                op,
                left,
                right,
                span,
            } => {
                locals[*dst] = Some(binary(
                    *op,
                    value(left, &locals),
                    value(right, &locals),
                    *span,
                )?);
            }
            Instruction::BranchFalse { condition, target } => {
                if value(condition, &locals) == Value::Bool(false) {
                    pc = *target;
                    continue;
                }
            }
            Instruction::Jump(target) => {
                pc = *target;
                continue;
            }
            Instruction::Print(op) => {
                let s = match value(op, &locals) {
                    Value::String(s) => s,
                    Value::Integer(i) => i.to_string(),
                    Value::Bool(b) => b.to_string(),
                };
                output.push_str(&s);
                output.push('\n');
            }
        }
        pc += 1;
    }
    Ok(output)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn executes_store_and_print_in_order() {
        let p = Program {
            locals: 1,
            instructions: vec![
                Instruction::Store(0, Operand::String("hello".into())),
                Instruction::Print(Operand::Local(0)),
            ],
        };
        assert_eq!(execute(&p).unwrap(), "hello\n");
    }
}

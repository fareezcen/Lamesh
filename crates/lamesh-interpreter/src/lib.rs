//! Interpreter for validated LIR.
use lamesh_ir::{self as ir, Instruction, Operand, Program};
use lamesh_source::Diagnostic;
/// Validate and execute LIR, collecting print output.
pub fn execute(program: &Program) -> Result<String, Diagnostic> {
    ir::validate(program)?;
    let mut locals = vec![String::new(); program.locals];
    let mut output = String::new();
    for ins in &program.instructions {
        let value = |op: &Operand| match op {
            Operand::String(s) => s.clone(),
            Operand::Local(i) => locals[*i].clone(),
        };
        match ins {
            Instruction::Store(i, op) => locals[*i] = value(op),
            Instruction::Print(op) => {
                output.push_str(&value(op));
                output.push('\n');
            }
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn executes_store_and_print_in_order() {
        let program = Program {
            locals: 1,
            instructions: vec![
                Instruction::Store(0, Operand::String("hello".into())),
                Instruction::Print(Operand::Local(0)),
            ],
        };
        assert_eq!(execute(&program).unwrap(), "hello\n");
    }
}

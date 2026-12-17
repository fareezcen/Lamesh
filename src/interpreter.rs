//! Interpreter for validated LIR.
use crate::{
    ir::{self, Instruction, Operand, Program},
    source::Diagnostic,
};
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

//! Experimental implementation of the documented LAMESH milestone-one subset.
pub mod interpreter;
pub mod ir;
pub mod lexer;
pub mod parser;
pub mod source;

use source::Diagnostic;
/// Compile source to validated LIR, or return a diagnostic.
pub fn compile(input: &str) -> Result<ir::Program, Diagnostic> {
    let tokens = lexer::lex(input)?;
    let ast = parser::parse(&tokens)?;
    ir::lower(&ast)
}
/// Compile and execute source, returning the program's output.
pub fn run(input: &str) -> Result<String, Diagnostic> {
    interpreter::execute(&compile(input)?)
}

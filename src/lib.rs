//! Experimental implementation of the documented LAMESH milestone-one subset.
pub use lamesh_interpreter as interpreter;
pub use lamesh_ir as ir;
pub use lamesh_lexer as lexer;
pub use lamesh_parser as parser;
pub use lamesh_source as source;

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

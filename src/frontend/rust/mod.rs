pub mod lexer;
pub mod parser;

use crate::diagnostics::TranspileError;
use crate::ir::Program;

pub fn parse_rust(source: &str) -> Result<Program, TranspileError> {
    let tokens = lexer::tokenize(source)?;
    parser::Parser::new(tokens).parse_program()
}

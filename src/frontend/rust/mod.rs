pub mod lexer;
pub mod parser;

use crate::diagnostics::TranspileError;
use crate::ir::Program;

pub fn parse_rust(source: &str) -> Result<Program, TranspileError> {
    let tokens = lexer::tokenize(source)?;
    parser::Parser::new(tokens).parse_program()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_array_reports_source_position() {
        let error = parse_rust("fn main() {\n    let a = [1, ;\n}").unwrap_err();
        assert_eq!(error.span.unwrap().line, 2);
    }
}

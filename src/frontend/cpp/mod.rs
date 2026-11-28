pub mod lexer;
pub mod parser;
pub mod preproc;

use crate::diagnostics::TranspileError;
use crate::ir::Program;
use std::collections::{HashMap, HashSet};

pub fn parse_cpp(source: &str) -> Result<Program, TranspileError> {
    let expanded = preproc::preprocess(source);
    let tokens = lexer::tokenize(&expanded)?;
    parser::Parser::new(tokens).parse_program()
}

pub(crate) fn parse_cpp_with_context(
    source: &str,
    initial_macros: &HashMap<String, preproc::MacroDef>,
    known_types: HashSet<String>,
) -> Result<Program, TranspileError> {
    let expanded = preproc::preprocess_with_macros(source, initial_macros);
    let tokens = lexer::tokenize(&expanded)?;
    parser::Parser::new_with_known_types(tokens, known_types).parse_program()
}

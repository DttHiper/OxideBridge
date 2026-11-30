pub mod lexer;
pub mod parser;
pub mod preproc;

use crate::diagnostics::TranspileError;
use crate::ir::Program;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

pub fn parse_cpp(source: &str) -> Result<Program, TranspileError> {
    let expanded = preproc::preprocess(source);
    let tokens = lexer::tokenize(&expanded)?;
    parser::Parser::new(tokens).parse_program()
}

pub fn parse_cpp_with_build_context(
    source: &str,
    defines: &BTreeMap<String, Option<String>>,
    include_dirs: &[PathBuf],
) -> Result<Program, TranspileError> {
    let empty_macros = HashMap::new();
    let expanded = preproc::preprocess_with_build_context(
        source,
        &empty_macros,
        defines,
        include_dirs,
        true,
    );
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

pub(crate) fn parse_cpp_with_context_and_build(
    source: &str,
    initial_macros: &HashMap<String, preproc::MacroDef>,
    known_types: HashSet<String>,
    defines: &BTreeMap<String, Option<String>>,
    include_dirs: &[PathBuf],
) -> Result<Program, TranspileError> {
    let expanded = preproc::preprocess_with_build_context(
        source,
        initial_macros,
        defines,
        include_dirs,
        false,
    );
    let tokens = lexer::tokenize(&expanded)?;
    parser::Parser::new_with_known_types(tokens, known_types).parse_program()
}

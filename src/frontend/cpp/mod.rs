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
    parse_for_target(source, defines, include_dirs, true, crate::diagnostics::Language::Rust)
}

pub(crate) fn parse_for_target(
    source: &str,
    defines: &BTreeMap<String, Option<String>>,
    include_dirs: &[PathBuf],
    inline_headers: bool,
    target: crate::diagnostics::Language,
) -> Result<Program, TranspileError> {
    let expanded = preproc::preprocess_with_build_context(
        source, &HashMap::new(), defines, include_dirs, inline_headers,
    );
    let tokens = lexer::tokenize(&expanded)?;
    // Rust consumes a synthetic argument slice. C++ would need the discarded va_list.
    if target == crate::diagnostics::Language::Cpp {
        if let Some(token) = tokens.iter().find(|t| matches!(t.kind, lexer::TokenKind::KwVaArg)) {
            return Err(TranspileError::new(
                "codegen",
                "Cannot reconstruct va_arg for C++ output without the original va_list",
                Some(token.span),
            ));
        }
    }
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

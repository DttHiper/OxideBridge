pub mod analyzer;
pub mod backend;
pub mod diagnostics;
pub mod formatter;
pub mod frontend;
pub mod ir;
pub mod json;
pub mod passes;
pub mod project;
pub mod server;
pub mod updater;
pub mod verifier;
pub mod zip;

use crate::diagnostics::{Language, TranspileError};
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct TranspileStats {
    pub parse_us: u128,
    pub pass_us: u128,
    pub codegen_us: u128,
    pub total_us: u128,
    pub ir_items: usize,
}

#[derive(Debug, Clone)]
pub struct TranspileResult {
    pub code: String,
    pub stats: TranspileStats,
}

/// Transpiles source code from `from` language to `to` language.
pub fn transpile(
    source: &str,
    from: Language,
    to: Language,
) -> Result<TranspileResult, TranspileError> {
    transpile_with_options(source, from, to, "c++20", true)
}

/// Transpiles source code with explicit target C++ standard and header-comment options.
pub fn transpile_with_options(
    source: &str,
    from: Language,
    to: Language,
    cpp_std: &str,
    emit_header_comment: bool,
) -> Result<TranspileResult, TranspileError> {
    let t0 = Instant::now();

    let mut program = match from {
        Language::Cpp => frontend::cpp::parse_cpp(source)?,
        Language::Rust => frontend::rust::parse_rust(source)?,
    };
    let t1 = Instant::now();

    let syms = passes::run_passes(&mut program, to);
    let t2 = Instant::now();

    let code = match to {
        Language::Cpp => backend::cpp_gen::generate_cpp_with_options(
            &program,
            &syms,
            cpp_std,
            emit_header_comment,
        ),
        Language::Rust => backend::rust_gen::generate_rust(&program, &syms),
    };
    let t3 = Instant::now();

    Ok(TranspileResult {
        code,
        stats: TranspileStats {
            parse_us: (t1 - t0).as_micros(),
            pass_us: (t2 - t1).as_micros(),
            codegen_us: (t3 - t2).as_micros(),
            total_us: (t3 - t0).as_micros(),
            ir_items: program.items.len(),
        },
    })
}

pub fn transpile_cpp_to_rust(source: &str) -> Result<String, TranspileError> {
    Ok(transpile(source, Language::Cpp, Language::Rust)?.code)
}

pub fn transpile_rust_to_cpp(source: &str) -> Result<String, TranspileError> {
    Ok(transpile(source, Language::Rust, Language::Cpp)?.code)
}

pub fn dump_ir(source: &str, from: Language) -> Result<String, TranspileError> {
    let mut program = match from {
        Language::Cpp => frontend::cpp::parse_cpp(source)?,
        Language::Rust => frontend::rust::parse_rust(source)?,
    };
    passes::run_passes(&mut program, from.opposite());
    Ok(ir::visitor::format_ir(&program))
}

pub mod analyzer;
pub mod audit;
pub mod auto_heal;
pub mod backend;
pub mod build_meta;
pub mod config;
pub mod diagnostics;
pub mod diff;
pub mod explain;
pub mod ffi;
pub mod formatter;
pub mod frontend;
pub mod git_diff;
pub mod hybrid;
pub mod ir;
pub mod json;
pub mod passes;
pub mod project;
pub mod server;
pub mod sourcemap;
pub mod updater;
pub mod verifier;
pub mod zip;

use crate::config::{NamingStyle, ProjectConfig};
use crate::diagnostics::{Language, TranspileError};
use std::collections::BTreeMap;
use std::path::PathBuf;

struct Timer(std::time::Instant);
impl Timer {
    fn start() -> Self {
        Self(std::time::Instant::now())
    }
    fn elapsed_us(&self) -> u128 {
        self.0.elapsed().as_micros()
    }
}

#[derive(Debug, Clone)]
pub struct TranspileOptions {
    pub cpp_std: String,
    pub emit_header_comment: bool,
    pub strict_safe_rust: bool,
    pub naming_style: NamingStyle,
    pub type_mappings: BTreeMap<String, String>,
    pub cpp_exceptions: bool,
    pub preproc_defines: BTreeMap<String, Option<String>>,
    pub include_dirs: Vec<PathBuf>,
}

impl Default for TranspileOptions {
    fn default() -> Self {
        Self {
            cpp_std: "c++20".to_string(),
            emit_header_comment: true,
            strict_safe_rust: false,
            naming_style: NamingStyle::Preserve,
            type_mappings: BTreeMap::new(),
            cpp_exceptions: false,
            preproc_defines: BTreeMap::new(),
            include_dirs: Vec::new(),
        }
    }
}

impl From<&ProjectConfig> for TranspileOptions {
    fn from(cfg: &ProjectConfig) -> Self {
        Self {
            cpp_std: cfg.cpp_std.clone(),
            emit_header_comment: true,
            strict_safe_rust: cfg.strict_safe_rust,
            naming_style: cfg.naming_style,
            type_mappings: cfg.type_mappings.clone(),
            cpp_exceptions: false,
            preproc_defines: BTreeMap::new(),
            include_dirs: Vec::new(),
        }
    }
}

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
    pub source_map: Vec<sourcemap::SourceMapEntry>,
    pub ir_nodes: Vec<sourcemap::IrNodeView>,
    pub explanations: Vec<sourcemap::ExplanationEntry>,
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
    let opts = TranspileOptions {
        cpp_std: cpp_std.to_string(),
        emit_header_comment,
        ..TranspileOptions::default()
    };
    transpile_with_config(source, from, to, &opts)
}

/// Transpiles source code using full `TranspileOptions` (including `oxidebridge.toml` settings).
pub fn transpile_with_config(
    source: &str,
    from: Language,
    to: Language,
    opts: &TranspileOptions,
) -> Result<TranspileResult, TranspileError> {
    let t0 = Timer::start();

    let mut program = match from {
        Language::Cpp => {
            if opts.preproc_defines.is_empty() && opts.include_dirs.is_empty() {
                frontend::cpp::parse_cpp(source)?
            } else {
                frontend::cpp::parse_cpp_with_build_context(
                    source,
                    &opts.preproc_defines,
                    &opts.include_dirs,
                )?
            }
        }
        Language::Rust => frontend::rust::parse_rust(source)?,
    };
    let parse_us = t0.elapsed_us();

    let t1 = Timer::start();
    let syms = passes::run_passes_with_options(
        &mut program,
        to,
        opts.naming_style,
        &opts.type_mappings,
    );
    let pass_us = t1.elapsed_us();

    let t2 = Timer::start();
    let code = match to {
        Language::Cpp => backend::cpp_gen::generate_cpp_with_full_options(
            &program,
            &syms,
            &opts.cpp_std,
            opts.emit_header_comment,
            opts.cpp_exceptions,
        ),
        Language::Rust => {
            backend::rust_gen::generate_rust_with_strict_safe(&program, &syms, opts.strict_safe_rust)
        }
    };
    let codegen_us = t2.elapsed_us();
    let (source_map, ir_nodes) =
        sourcemap::build_source_map_and_ir_nodes(&program, source, &code, from, to);
    let explanations = explain::build_explanations(&program, source, &code, from, to);

    Ok(TranspileResult {
        code,
        stats: TranspileStats {
            parse_us,
            pass_us,
            codegen_us,
            total_us: t0.elapsed_us(),
            ir_items: program.items.len(),
        },
        source_map,
        ir_nodes,
        explanations,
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

pub fn dump_ir_with_nodes(
    source: &str,
    from: Language,
) -> Result<(String, Vec<sourcemap::IrNodeView>), TranspileError> {
    let mut program = match from {
        Language::Cpp => frontend::cpp::parse_cpp(source)?,
        Language::Rust => frontend::rust::parse_rust(source)?,
    };
    passes::run_passes(&mut program, from.opposite());
    let text = ir::visitor::format_ir(&program);
    let nodes = sourcemap::build_ir_nodes(&program);
    Ok((text, nodes))
}

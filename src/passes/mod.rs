pub mod cpp_lowering;
pub mod mutability;
pub mod normalize;
pub mod symbols;

use crate::diagnostics::Language;
use crate::ir::Program;
use symbols::SymbolTable;

/// Runs all middle-end normalization and analysis passes, returning the symbol table.
pub fn run_passes(program: &mut Program, target: Language) -> SymbolTable {
    if target == Language::Rust {
        cpp_lowering::lower_cpp_for_rust(program);
    }
    let syms = SymbolTable::from_program(program);
    normalize::normalize_program(program, &syms);
    if target == Language::Rust {
        mutability::infer_mutability(program, &syms);
    }
    SymbolTable::from_program(program)
}

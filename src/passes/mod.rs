pub mod config_pass;
pub mod cpp_lowering;
pub mod exceptions;
pub mod lifetimes;
pub mod mutability;
pub mod naming;
pub mod normalize;
pub mod symbols;

use crate::config::NamingStyle;
use crate::diagnostics::Language;
use crate::ir::Program;
use std::collections::BTreeMap;
use symbols::SymbolTable;

/// Runs all middle-end normalization and analysis passes, returning the symbol table.
pub fn run_passes(program: &mut Program, target: Language) -> SymbolTable {
    run_passes_with_options(program, target, NamingStyle::Preserve, &BTreeMap::new())
}

/// Runs all middle-end passes with explicit naming style and custom type mappings.
pub fn run_passes_with_options(
    program: &mut Program,
    target: Language,
    naming_style: NamingStyle,
    type_mappings: &BTreeMap<String, String>,
) -> SymbolTable {
    config_pass::apply_type_mappings(program, type_mappings);
    if target == Language::Rust {
        cpp_lowering::lower_cpp_for_rust(program);
        exceptions::lower_exceptions_to_result(program);
    }
    if naming_style == NamingStyle::Idiomatic {
        let plan = naming::RenamePlan::from_programs(&[program], target);
        plan.apply(program);
    }
    let syms = SymbolTable::from_program(program);
    normalize::normalize_program(program, &syms);
    if target == Language::Rust {
        mutability::infer_mutability(program, &syms);
        lifetimes::infer_zero_copy_and_lifetimes(program);
    }
    SymbolTable::from_program(program)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontend::cpp::parse_cpp;
    use crate::ir::{Item, Stmt};

    #[test]
    fn mutation_is_inferred_only_for_the_written_binding() {
        let mut program = parse_cpp("int f() { int x = 1; int y = 2; x += y; return x; }").unwrap();
        run_passes(&mut program, Language::Rust);
        let Item::Function(f) = &program.items[0] else { panic!("expected function") };
        assert!(matches!(f.body[0], Stmt::VarDecl { mutable: true, .. }));
        assert!(matches!(f.body[1], Stmt::VarDecl { mutable: false, .. }));
    }
}

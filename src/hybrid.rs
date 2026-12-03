use crate::backend::rust_gen::{generate_rust_module, rust_type_with_poly, RustModuleOptions};
use crate::backend::sanitize_rust_ident;
use crate::diagnostics::TranspileError;
use crate::ffi::generate_c_header_from_rust;
use crate::frontend::cpp::parse_cpp_with_context_and_build;
use crate::frontend::cpp::preproc::{collect_macros, preprocess, scan_directives};
use crate::frontend::cpp::lexer::{tokenize, TokenKind};
use crate::ir::*;
use crate::passes::symbols::SymbolTable;
use crate::passes::{cpp_lowering, mutability, normalize};
use crate::project::{normalize_project_files, ProjectFile};
use crate::TranspileOptions;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;

#[derive(Debug, Clone)]
pub struct HybridProjectResult {
    pub files: Vec<ProjectFile>,
    pub converted_modules: Vec<String>,
    pub kept_cpp_files: Vec<String>,
    pub exported_symbols: Vec<String>,
}

fn file_stem_lower(path: &str) -> String {
    let base = path.rsplit('/').next().unwrap_or(path);
    base.rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(base)
        .to_ascii_lowercase()
}

fn is_header(path: &str) -> bool {
    let l = path.to_ascii_lowercase();
    l.ends_with(".h") || l.ends_with(".hpp") || l.ends_with(".hh") || l.ends_with(".hxx")
}

fn is_c_ffi_compatible_type(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Void
            | Type::Bool
            | Type::Char
            | Type::I8
            | Type::I16
            | Type::I32
            | Type::I64
            | Type::ISize
            | Type::U8
            | Type::U16
            | Type::U32
            | Type::U64
            | Type::USize
            | Type::F32
            | Type::F64
            | Type::StaticStr
            | Type::RawPtr { .. }
            | Type::Named(_)
    )
}

fn rust_c_abi_type(ty: &Type) -> String {
    let empty = HashSet::new();
    match ty {
        Type::StaticStr => "*const std::os::raw::c_char".to_string(),
        Type::Char => "std::os::raw::c_char".to_string(),
        other => rust_type_with_poly(other, &empty),
    }
}

/// Generates a hybrid Rust (`staticlib`) + C++ project where only `convert_modules`
/// are transpiled to Rust and connected to the remaining C++ files via `extern "C"` FFI.
pub fn generate_hybrid_project(
    project_name: &str,
    input_files: &[ProjectFile],
    convert_modules: &[String],
    opts: &TranspileOptions,
) -> Result<HybridProjectResult, TranspileError> {
    let files = normalize_project_files(input_files);
    if files.is_empty() {
        return Err(TranspileError::new(
            "hybrid",
            "No C/C++ files found in project",
            None,
        ));
    }

    let selectors: Vec<String> = convert_modules
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    if selectors.is_empty() {
        return Err(TranspileError::new(
            "hybrid",
            "No modules specified for --convert",
            None,
        ));
    }

    let mut selected_files: Vec<&ProjectFile> = Vec::new();
    let mut kept_files: Vec<&ProjectFile> = Vec::new();
    for f in &files {
        let lower_path = f.path.to_ascii_lowercase();
        let stem = file_stem_lower(&f.path);
        let matched = selectors.iter().any(|sel| {
            lower_path == *sel
                || lower_path.ends_with(&format!("/{}", sel))
                || stem == *sel
                || sel.trim_end_matches(".cpp").trim_end_matches(".h") == stem
        });
        if matched {
            selected_files.push(f);
        } else {
            kept_files.push(f);
        }
    }

    if selected_files.is_empty() {
        let avail: Vec<String> = files
            .iter()
            .filter(|f| !is_header(&f.path))
            .map(|f| file_stem_lower(&f.path))
            .collect();
        return Err(TranspileError::new(
            "hybrid",
            format!(
                "No project files matched --convert {:?}. Available modules: {}",
                convert_modules,
                avail.join(", ")
            ),
            None,
        ));
    }

    // Collect macros and known types across the whole C++ project
    let mut all_macros = HashMap::new();
    let mut known_types = HashSet::new();
    for f in &files {
        collect_macros(&f.content, &mut all_macros);
        let pre = preprocess(&f.content);
        if let Ok(toks) = tokenize(&pre) {
            for i in 0..toks.len() {
                if matches!(
                    toks[i].kind,
                    TokenKind::KwStruct | TokenKind::KwClass | TokenKind::KwEnum
                ) {
                    if let Some(TokenKind::Ident(n)) = toks.get(i + 1).map(|t| &t.kind) {
                        known_types.insert(n.clone());
                    }
                }
            }
        }
    }

    // Group selected files by module stem
    let mut mod_buckets: BTreeMap<String, Vec<Item>> = BTreeMap::new();
    let mut converted_headers: Vec<String> = Vec::new();
    for f in &selected_files {
        if is_header(&f.path) {
            converted_headers.push(f.path.clone());
        }
        let stem = sanitize_rust_ident(&file_stem_lower(&f.path));
        let prog = parse_cpp_with_context_and_build(
            &f.content,
            &all_macros,
            known_types.clone(),
            &opts.preproc_defines,
            &opts.include_dirs,
        )?;
        let bucket = mod_buckets.entry(stem).or_default();
        for it in prog.items {
            // Skip forward-decl structs or declaration-only prototypes if we have definitions
            if let Item::Struct(ref s) = it {
                if s.is_forward_decl {
                    continue;
                }
            }
            if let Item::Function(ref func) = it {
                if func.is_extern && func.body.is_empty() {
                    continue;
                }
            }
            bucket.push(it);
        }
    }

    let mut out_files: Vec<ProjectFile> = Vec::new();
    let mut converted_modules: Vec<String> = Vec::new();
    let mut exported_symbols: Vec<String> = Vec::new();

    let mut ffi_exports_rs = String::new();
    let _ = writeln!(
        ffi_exports_rs,
        "// Auto-generated C ABI FFI export layer for OxideBridge Hybrid Project\n#![allow(dead_code, non_camel_case_types, non_snake_case)]\n"
    );

    let mut lib_rs = String::new();
    let _ = writeln!(lib_rs, "// Generated by OxideBridge Hybrid Project Generator\n");

    let empty_poly = HashSet::new();
    let empty_var = HashSet::new();

    for (mod_name, mut items) in mod_buckets {
        converted_modules.push(mod_name.clone());
        let _ = writeln!(lib_rs, "pub mod {};", mod_name);

        let mut mod_prog = Program {
            items: std::mem::take(&mut items),
        };
        cpp_lowering::lower_cpp_for_rust(&mut mod_prog);
        let syms = SymbolTable::from_program(&mod_prog);
        normalize::normalize_program(&mut mod_prog, &syms);
        mutability::infer_mutability(&mut mod_prog, &syms);
        let syms = SymbolTable::from_program(&mod_prog);

        let mod_opts = RustModuleOptions {
            is_module: true,
            is_main_module: false,
            mod_decls: &[],
            use_modules: &[],
            shared_globals: None,
            global_poly_roots: Some(&empty_poly),
            global_variadic_fns: Some(&empty_var),
            strict_safe: false,
        };
        let mod_code = generate_rust_module(&mod_prog, &syms, &mod_opts);
        out_files.push(ProjectFile {
            path: format!("rust_bridge/src/{}.rs", mod_name),
            content: mod_code,
        });

        // Emit FFI wrappers for C-compatible functions & structs in this module
        for it in &mod_prog.items {
            match it {
                Item::Struct(s) if !s.is_forward_decl && s.template_params.is_empty() => {
                    if s.fields.iter().all(|f| is_c_ffi_compatible_type(&f.ty)) {
                        let sname = sanitize_rust_ident(&s.name);
                        let _ = writeln!(ffi_exports_rs, "#[repr(C)]\n#[derive(Debug, Clone, Copy)]\npub struct {} {{", sname);
                        for f in &s.fields {
                            let _ = writeln!(
                                ffi_exports_rs,
                                "    pub {}: {},",
                                sanitize_rust_ident(&f.name),
                                rust_c_abi_type(&f.ty)
                            );
                        }
                        let _ = writeln!(ffi_exports_rs, "}}\n");
                    }
                }
                Item::Function(f) if f.name != "main" && !f.is_static && f.template_params.is_empty() => {
                    if f.params.iter().all(|p| is_c_ffi_compatible_type(&p.ty))
                        && is_c_ffi_compatible_type(&f.return_type)
                    {
                        let fname = sanitize_rust_ident(&f.name);
                        exported_symbols.push(fname.clone());
                        let ps: Vec<String> = f
                            .params
                            .iter()
                            .map(|p| {
                                format!(
                                    "{}: {}",
                                    sanitize_rust_ident(&p.name),
                                    rust_c_abi_type(&p.ty)
                                )
                            })
                            .collect();
                        let args: Vec<String> = f
                            .params
                            .iter()
                            .map(|p| sanitize_rust_ident(&p.name))
                            .collect();
                        let ret_sig = if f.return_type == Type::Void {
                            String::new()
                        } else {
                            format!(" -> {}", rust_c_abi_type(&f.return_type))
                        };
                        let _ = writeln!(
                            ffi_exports_rs,
                            "#[no_mangle]\npub extern \"C\" fn {}({}){} {{\n    crate::{}::{}({})\n}}\n",
                            fname,
                            ps.join(", "),
                            ret_sig,
                            mod_name,
                            fname,
                            args.join(", ")
                        );
                    }
                }
                _ => {}
            }
        }
        let _ = scan_directives;
    }

    let _ = writeln!(lib_rs, "pub mod ffi_exports;\npub use ffi_exports::*;");
    out_files.push(ProjectFile {
        path: "rust_bridge/src/ffi_exports.rs".to_string(),
        content: ffi_exports_rs.clone(),
    });
    out_files.push(ProjectFile {
        path: "rust_bridge/src/lib.rs".to_string(),
        content: lib_rs,
    });

    let crate_slug = sanitize_rust_ident(project_name).to_ascii_lowercase();
    let lib_crate_name = format!("{}_bridge", crate_slug);
    let cargo_toml = format!(
        "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\nname = \"{}\"\ncrate-type = [\"staticlib\"]\n",
        lib_crate_name, lib_crate_name
    );
    out_files.push(ProjectFile {
        path: "rust_bridge/Cargo.toml".to_string(),
        content: cargo_toml,
    });

    // Generate C/C++ FFI header from the Rust FFI export layer
    let bridge_header =
        generate_c_header_from_rust(&ffi_exports_rs, Some("OXIDE_HYBRID_BRIDGE_H"))?;
    out_files.push(ProjectFile {
        path: "include/oxide_hybrid_bridge.h".to_string(),
        content: bridge_header,
    });

    // Generate drop-in shim headers for each converted C++ header
    for hpath in &converted_headers {
        let shim = format!(
            "/* Shim header generated by OxideBridge Hybrid Mode for {} */\n#pragma once\n#include \"oxide_hybrid_bridge.h\"\n",
            hpath
        );
        out_files.push(ProjectFile {
            path: format!("include/{}", hpath.trim_start_matches('/')),
            content: shim,
        });
    }

    // Keep remaining C++ files under cpp/
    let mut kept_cpp_files = Vec::new();
    let mut kept_cpp_sources = Vec::new();
    for f in &kept_files {
        let rel = format!("cpp/{}", f.path.trim_start_matches('/'));
        kept_cpp_files.push(f.path.clone());
        if !is_header(&f.path) {
            kept_cpp_sources.push(rel.clone());
        }
        out_files.push(ProjectFile {
            path: rel,
            content: f.content.clone(),
        });
    }

    let std_num = match opts.cpp_std.to_ascii_lowercase().as_str() {
        "c++17" | "17" => "17",
        "c++23" | "23" => "23",
        _ => "20",
    };
    let cmake = format!(
        "cmake_minimum_required(VERSION 3.16)\nproject({} LANGUAGES CXX)\nset(CMAKE_CXX_STANDARD {})\nset(CMAKE_CXX_STANDARD_REQUIRED ON)\n\nset(RUST_BRIDGE_DIR \"${{CMAKE_CURRENT_SOURCE_DIR}}/rust_bridge\")\nif(WIN32)\n    set(RUST_BRIDGE_LIB \"${{RUST_BRIDGE_DIR}}/target/release/{}.lib\")\nelse()\n    set(RUST_BRIDGE_LIB \"${{RUST_BRIDGE_DIR}}/target/release/lib{}.a\")\nendif()\n\nadd_custom_command(\n    OUTPUT \"${{RUST_BRIDGE_LIB}}\"\n    COMMAND cargo build --release\n    WORKING_DIRECTORY \"${{RUST_BRIDGE_DIR}}\"\n    COMMENT \"Building Rust staticlib bridge...\"\n)\nadd_custom_target(rust_bridge_target ALL DEPENDS \"${{RUST_BRIDGE_LIB}}\")\n\nadd_executable({}\n    {}\n)\nadd_dependencies({} rust_bridge_target)\ntarget_include_directories({} PRIVATE \"${{CMAKE_CURRENT_SOURCE_DIR}}/include\" \"${{CMAKE_CURRENT_SOURCE_DIR}}/cpp\")\ntarget_link_libraries({} PRIVATE \"${{RUST_BRIDGE_LIB}}\")\nif(WIN32)\n    target_link_libraries({} PRIVATE ws2_32 userenv bcrypt ntdll)\nelseif(UNIX AND NOT APPLE)\n    target_link_libraries({} PRIVATE pthread dl m)\nendif()\n",
        crate_slug,
        std_num,
        lib_crate_name,
        lib_crate_name,
        crate_slug,
        kept_cpp_sources.join("\n    "),
        crate_slug,
        crate_slug,
        crate_slug,
        crate_slug,
        crate_slug,
    );
    out_files.push(ProjectFile {
        path: "CMakeLists.txt".to_string(),
        content: cmake,
    });

    Ok(HybridProjectResult {
        files: out_files,
        converted_modules,
        kept_cpp_files,
        exported_symbols,
    })
}

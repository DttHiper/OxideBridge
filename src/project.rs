use crate::backend::cpp_gen::{generate_cpp_common_header, generate_cpp_module_pair};
use crate::backend::rust_gen::{generate_rust_module, RustModuleOptions};
use crate::backend::{sanitize_cpp_ident, sanitize_rust_ident};
use crate::diagnostics::{Language, TranspileError};
use crate::frontend::cpp::lexer::{tokenize, TokenKind};
use crate::frontend::cpp::{parse_cpp_with_context, parse_cpp_with_context_and_build};
use crate::frontend::cpp::preproc::{collect_macros, preprocess, scan_directives, MacroDef};
use crate::frontend::rust::parse_rust;
use crate::ir::*;
use crate::passes::symbols::SymbolTable;
use crate::passes::{cpp_lowering, mutability, normalize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::time::Instant;

fn start_timer() -> Instant {
    Instant::now()
}
fn elapsed_us(t: Instant) -> u128 {
    t.elapsed().as_micros()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyEdge {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Default)]
pub struct ProjectAnalysis {
    pub includes: Vec<DependencyEdge>,
    pub circular_deps: Vec<Vec<String>>,
    pub header_guards: Vec<(String, String)>,
    pub forward_decls: Vec<String>,
    pub modules: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ProjectTranspileResult {
    pub files: Vec<ProjectFile>,
    pub analysis: ProjectAnalysis,
    pub total_us: u128,
}

fn is_header_ext(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".h")
        || lower.ends_with(".hpp")
        || lower.ends_with(".hh")
        || lower.ends_with(".hxx")
}

fn is_source_ext(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".cpp")
        || lower.ends_with(".cc")
        || lower.ends_with(".cxx")
        || lower.ends_with(".c")
}

fn normalize_rel_path(p: &str) -> String {
    let replaced = p.replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for seg in replaced.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

fn strip_common_top_dir(files: &[(String, String)]) -> Vec<ProjectFile> {
    let first_seg = files
        .first()
        .and_then(|(p, _)| p.split('/').next())
        .map(|s| s.to_string());
    let should_strip = if let Some(ref seg) = first_seg {
        !seg.is_empty()
            && files.len() > 1
            && files
                .iter()
                .all(|(p, _)| p.starts_with(&format!("{}/", seg)))
    } else {
        false
    };
    files
        .iter()
        .map(|(p, c)| {
            let path = if should_strip {
                let prefix = format!("{}/", first_seg.as_ref().unwrap());
                p.strip_prefix(&prefix).unwrap_or(p).to_string()
            } else {
                p.clone()
            };
            ProjectFile {
                path,
                content: c.clone(),
            }
        })
        .collect()
}

fn file_stem_lower(path: &str) -> String {
    let base = path.rsplit('/').next().unwrap_or(path);
    let stem = base.rsplit_once('.').map(|(s, _)| s).unwrap_or(base);
    sanitize_rust_ident(&stem.to_ascii_lowercase())
}

fn resolve_include(from_path: &str, inc: &str, all_paths: &HashSet<String>) -> Option<String> {
    let inc_norm = normalize_rel_path(inc);
    if all_paths.contains(&inc_norm) {
        return Some(inc_norm);
    }
    if let Some((dir, _)) = from_path.rsplit_once('/') {
        let joined = normalize_rel_path(&format!("{}/{}", dir, inc_norm));
        if all_paths.contains(&joined) {
            return Some(joined);
        }
    }
    let inc_base = inc_norm.rsplit('/').next().unwrap_or(&inc_norm);
    let matches: Vec<&String> = all_paths
        .iter()
        .filter(|p| p.rsplit('/').next().unwrap_or(p.as_str()) == inc_base)
        .collect();
    if matches.len() == 1 {
        return Some(matches[0].clone());
    }
    None
}

fn detect_cycles(
    nodes: &[String],
    adj: &HashMap<String, Vec<String>>,
) -> Vec<Vec<String>> {
    let mut state: HashMap<&str, u8> = HashMap::new(); // 0=unvisited, 1=visiting, 2=done
    let mut stack: Vec<String> = Vec::new();
    let mut cycles: Vec<Vec<String>> = Vec::new();

    fn dfs<'a>(
        u: &'a str,
        adj: &'a HashMap<String, Vec<String>>,
        state: &mut HashMap<&'a str, u8>,
        stack: &mut Vec<String>,
        cycles: &mut Vec<Vec<String>>,
    ) {
        state.insert(u, 1);
        stack.push(u.to_string());
        if let Some(nbrs) = adj.get(u) {
            for v in nbrs {
                match state.get(v.as_str()).copied().unwrap_or(0) {
                    1 => {
                        if let Some(pos) = stack.iter().position(|x| x == v) {
                            let mut cyc = stack[pos..].to_vec();
                            cyc.push(v.clone());
                            cycles.push(cyc);
                        }
                    }
                    0 => dfs(v.as_str(), adj, state, stack, cycles),
                    _ => {}
                }
            }
        }
        stack.pop();
        state.insert(u, 2);
    }

    for n in nodes {
        if state.get(n.as_str()).copied().unwrap_or(0) == 0 {
            dfs(n.as_str(), adj, &mut state, &mut stack, &mut cycles);
        }
    }
    cycles
}

fn collect_transitive_macros(
    file: &str,
    content_map: &HashMap<String, &str>,
    adj: &HashMap<String, Vec<String>>,
) -> HashMap<String, MacroDef> {
    let mut visited = HashSet::new();
    let mut order = Vec::new();

    fn walk(
        cur: &str,
        adj: &HashMap<String, Vec<String>>,
        visited: &mut HashSet<String>,
        order: &mut Vec<String>,
    ) {
        if !visited.insert(cur.to_string()) {
            return;
        }
        if let Some(deps) = adj.get(cur) {
            for d in deps {
                walk(d, adj, visited, order);
            }
        }
        order.push(cur.to_string());
    }

    walk(file, adj, &mut visited, &mut order);
    let mut macros = HashMap::new();
    for f in order {
        if let Some(src) = content_map.get(&f) {
            collect_macros(src, &mut macros);
        }
    }
    macros
}

fn prescan_type_names(files: &[ProjectFile]) -> HashSet<String> {
    let mut types = HashSet::new();
    for f in files {
        let pre = preprocess(&f.content);
        if let Ok(toks) = tokenize(&pre) {
            for i in 0..toks.len() {
                match &toks[i].kind {
                    TokenKind::KwStruct | TokenKind::KwClass | TokenKind::KwEnum | TokenKind::KwUnion => {
                        if let Some(TokenKind::Ident(name)) = toks.get(i + 1).map(|t| &t.kind) {
                            types.insert(name.clone());
                        }
                    }
                    TokenKind::KwUsing => {
                        if let (
                            Some(TokenKind::Ident(name)),
                            Some(TokenKind::Eq),
                        ) = (toks.get(i + 1).map(|t| &t.kind), toks.get(i + 2).map(|t| &t.kind))
                        {
                            types.insert(name.clone());
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    types
}

/// Filters C/C++ project files, normalizes relative paths, and strips a shared top directory.
pub fn normalize_project_files(input_files: &[ProjectFile]) -> Vec<ProjectFile> {
    let raw_cpp: Vec<(String, String)> = input_files
        .iter()
        .map(|f| (normalize_rel_path(&f.path), f.content.clone()))
        .filter(|(p, _)| is_header_ext(p) || is_source_ext(p))
        .collect();
    strip_common_top_dir(&raw_cpp)
}

/// Recursively collects C/C++ header and source files under `dir` relative to `root`.
pub fn collect_project_dir_files(root: &Path, dir: &Path, out: &mut Vec<ProjectFile>) {
    let defaults = ["target".to_string(), ".git".to_string(), "node_modules".to_string(), "build".to_string()];
    collect_project_dir_files_with_ignores(root, dir, &defaults, out);
}

/// Recursively collects C/C++ header and source files while skipping `ignore_dirs`.
pub fn collect_project_dir_files_with_ignores(
    root: &Path,
    dir: &Path,
    ignore_dirs: &[String],
    out: &mut Vec<ProjectFile>,
) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.filter_map(|e| e.ok().map(|x| x.path())).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            let dname = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if ignore_dirs.iter().any(|ig| ig == dname) {
                continue;
            }
            collect_project_dir_files_with_ignores(root, &p, ignore_dirs, out);
        } else if p.is_file() {
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if matches!(
                ext.as_str(),
                "h" | "hpp" | "hh" | "hxx" | "cpp" | "cc" | "cxx" | "c"
            ) {
                if let (Ok(rel), Ok(content)) = (p.strip_prefix(root), fs::read_to_string(&p)) {
                    out.push(ProjectFile {
                        path: rel.to_string_lossy().replace('\\', "/"),
                        content,
                    });
                }
            }
        }
    }
}

/// Returns `true` when `dir` represents a multi-file C/C++ project rather than a flat single-file batch folder.
pub fn is_multifile_cpp_dir(dir: &Path) -> bool {
    if let Ok(rd) = fs::read_dir(dir) {
        let has_top_rust = rd
            .filter_map(|e| e.ok().map(|x| x.path()))
            .any(|p| p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("rs"));
        if has_top_rust {
            return false;
        }
    }
    let mut files = Vec::new();
    collect_project_dir_files(dir, dir, &mut files);
    if files.is_empty() {
        return false;
    }
    if files.iter().any(|f| is_header_ext(&f.path)) {
        return true;
    }
    if files.len() >= 2 {
        let all_paths: HashSet<String> = files.iter().map(|f| f.path.clone()).collect();
        for f in &files {
            let dirs = scan_directives(&f.content);
            for inc in &dirs.includes {
                if resolve_include(&f.path, inc, &all_paths).is_some() {
                    return true;
                }
            }
        }
    }
    false
}

/// Dumps IR for a C++ project file (or all files) using project-wide macros and known types.
pub fn dump_project_file_ir(
    input_files: &[ProjectFile],
    active_path: Option<&str>,
) -> Result<String, TranspileError> {
    let files = normalize_project_files(input_files);
    if files.is_empty() {
        return Err(TranspileError::new(
            "project",
            "No C/C++ (.h, .hpp, .cpp) files found in project",
            None,
        ));
    }

    let all_paths: HashSet<String> = files.iter().map(|f| f.path.clone()).collect();
    let content_map: HashMap<String, &str> = files
        .iter()
        .map(|f| (f.path.clone(), f.content.as_str()))
        .collect();
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    for f in &files {
        let dirs = scan_directives(&f.content);
        let deps = dirs
            .includes
            .iter()
            .filter_map(|inc| resolve_include(&f.path, inc, &all_paths))
            .collect();
        adj.insert(f.path.clone(), deps);
    }
    let known_types = prescan_type_names(&files);

    let active_norm = active_path.map(normalize_rel_path);
    let matched: Vec<&ProjectFile> = if let Some(ref target) = active_norm {
        let exact: Vec<&ProjectFile> = files
            .iter()
            .filter(|f| f.path == *target || f.path.ends_with(&format!("/{}", target)))
            .collect();
        if exact.is_empty() {
            files.iter().collect()
        } else {
            exact
        }
    } else {
        files.iter().collect()
    };

    let multiple = matched.len() > 1;
    let mut sections = Vec::with_capacity(matched.len());
    for f in matched {
        let macros = collect_transitive_macros(&f.path, &content_map, &adj);
        let mut prog = parse_cpp_with_context(&f.content, &macros, known_types.clone())?;
        crate::passes::run_passes(&mut prog, Language::Rust);
        let ir = crate::ir::visitor::format_ir(&prog);
        if multiple {
            sections.push(format!("// === {} ===\n{}", f.path, ir));
        } else {
            sections.push(ir);
        }
    }
    Ok(sections.join("\n"))
}

/// Transpiles a multi-file C++ project (`.h`/`.hpp`/`.cpp`) into a modular Rust Cargo crate.
pub fn transpile_cpp_project(
    project_name: &str,
    input_files: &[ProjectFile],
) -> Result<ProjectTranspileResult, TranspileError> {
    transpile_cpp_project_with_options(project_name, input_files, &crate::TranspileOptions::default())
}

/// Transpiles a multi-file C++ project with explicit `TranspileOptions` (naming style, type mappings).
pub fn transpile_cpp_project_with_options(
    project_name: &str,
    input_files: &[ProjectFile],
    opts: &crate::TranspileOptions,
) -> Result<ProjectTranspileResult, TranspileError> {
    let t0 = start_timer();

    let files = normalize_project_files(input_files);
    if files.is_empty() {
        return Err(TranspileError::new(
            "project",
            "No C/C++ (.h, .hpp, .cpp) files found in project",
            None,
        ));
    }
    let all_paths: HashSet<String> = files.iter().map(|f| f.path.clone()).collect();
    let content_map: HashMap<String, &str> = files
        .iter()
        .map(|f| (f.path.clone(), f.content.as_str()))
        .collect();

    let mut analysis = ProjectAnalysis::default();
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    let mut node_list: Vec<String> = Vec::new();

    for f in &files {
        node_list.push(f.path.clone());
        let dirs = scan_directives(&f.content);
        if let Some(guard) = dirs.header_guard {
            analysis.header_guards.push((f.path.clone(), guard));
        } else if dirs.pragma_once {
            analysis
                .header_guards
                .push((f.path.clone(), "#pragma once".to_string()));
        }
        let mut deps = Vec::new();
        for inc in &dirs.includes {
            if let Some(resolved) = resolve_include(&f.path, inc, &all_paths) {
                analysis.includes.push(DependencyEdge {
                    from: f.path.clone(),
                    to: resolved.clone(),
                });
                deps.push(resolved);
            }
        }
        adj.insert(f.path.clone(), deps);
    }

    analysis.circular_deps = detect_cycles(&node_list, &adj);

    let known_types = prescan_type_names(&files);

    // Parse every file into IR
    let mut parsed_headers: Vec<(String, Program)> = Vec::new();
    let mut parsed_sources: Vec<(String, Program)> = Vec::new();

    for f in &files {
        let macros = collect_transitive_macros(&f.path, &content_map, &adj);
        let mut prog = if opts.preproc_defines.is_empty() && opts.include_dirs.is_empty() {
            parse_cpp_with_context(&f.content, &macros, known_types.clone())?
        } else {
            parse_cpp_with_context_and_build(
                &f.content,
                &macros,
                known_types.clone(),
                &opts.preproc_defines,
                &opts.include_dirs,
            )?
        };
        if !opts.type_mappings.is_empty() {
            crate::passes::config_pass::apply_type_mappings(&mut prog, &opts.type_mappings);
        }
        if is_header_ext(&f.path) {
            parsed_headers.push((f.path.clone(), prog));
        } else {
            parsed_sources.push((f.path.clone(), prog));
        }
    }

    if opts.naming_style == crate::config::NamingStyle::Idiomatic {
        let mut all_progs: Vec<Program> = parsed_headers
            .iter()
            .chain(parsed_sources.iter())
            .map(|(_, p)| p.clone())
            .collect();
        let refs: Vec<&Program> = all_progs.iter().collect();
        let plan = crate::passes::naming::RenamePlan::from_programs(&refs, Language::Rust);
        for (_, p) in &mut parsed_headers {
            plan.apply(p);
        }
        for (_, p) in &mut parsed_sources {
            plan.apply(p);
        }
        let _ = &mut all_progs;
    }

    // Assign module names to .cpp files
    let mut source_mod_names: Vec<(String, String)> = Vec::new();
    let mut used_mods: HashSet<String> = HashSet::new();
    used_mods.insert("common".to_string());

    for (path, prog) in &parsed_sources {
        let has_main = prog
            .items
            .iter()
            .any(|it| matches!(it, Item::Function(f) if f.name == "main"));
        let mut mname = if has_main {
            "main".to_string()
        } else {
            file_stem_lower(path)
        };
        if !has_main && used_mods.contains(&mname) {
            let mut idx = 2usize;
            while used_mods.contains(&format!("{}_{}", mname, idx)) {
                idx += 1;
            }
            mname = format!("{}_{}", mname, idx);
        }
        used_mods.insert(mname.clone());
        source_mod_names.push((path.clone(), mname));
    }

    let mut cpp_stem_to_mod: HashMap<String, String> = HashMap::new();
    for (p, m) in &source_mod_names {
        if m != "main" {
            cpp_stem_to_mod
                .entry(file_stem_lower(p))
                .or_insert_with(|| m.clone());
        }
    }

    // Module item buckets
    let mut mod_items: BTreeMap<String, Vec<Item>> = BTreeMap::new();
    mod_items.insert("common".to_string(), Vec::new());
    for (_, m) in &source_mod_names {
        mod_items.entry(m.clone()).or_default();
    }

    let mut struct_owner: HashMap<String, String> = HashMap::new();
    let mut forward_decls_set: HashSet<String> = HashSet::new();
    let mut shared_globals: HashMap<String, (Type, Expr)> = HashMap::new();
    let mut out_of_line_static_fields: HashMap<String, Vec<StaticField>> = HashMap::new();
    let mut header_method_defaults: HashMap<(String, String), Vec<Option<Expr>>> = HashMap::new();

    // 1. Distribute header items
    for (hpath, prog) in parsed_headers {
        let hstem = file_stem_lower(&hpath);
        let paired_mod = cpp_stem_to_mod
            .get(&hstem)
            .cloned()
            .unwrap_or_else(|| "common".to_string());

        for item in prog.items {
            match item {
                Item::Struct(s) => {
                    if s.is_forward_decl {
                        forward_decls_set.insert(s.name);
                        continue;
                    }
                    struct_owner.insert(s.name.clone(), paired_mod.clone());
                    mod_items
                        .entry(paired_mod.clone())
                        .or_default()
                        .push(Item::Struct(s));
                }
                Item::Enum(e) => {
                    mod_items
                        .entry(paired_mod.clone())
                        .or_default()
                        .push(Item::Enum(e));
                }
                Item::Impl(mut imp) => {
                    let mut keep_methods = Vec::new();
                    for m in imp.methods {
                        if m.is_extern && m.body.is_empty() {
                            header_method_defaults.insert(
                                (imp.target.clone(), m.name.clone()),
                                m.params.iter().map(|p| p.default_val.clone()).collect(),
                            );
                        } else {
                            keep_methods.push(m);
                        }
                    }
                    imp.methods = keep_methods;
                    if !imp.methods.is_empty() {
                        let owner = struct_owner
                            .get(&imp.target)
                            .cloned()
                            .unwrap_or_else(|| paired_mod.clone());
                        mod_items.entry(owner).or_default().push(Item::Impl(imp));
                    }
                }
                Item::Function(mut f) => {
                    // Header inline / helper functions go to `common` so all modules can use them
                    f.is_pub = !f.is_static;
                    mod_items
                        .entry("common".to_string())
                        .or_default()
                        .push(Item::Function(f));
                }
                Item::Const(_) | Item::TypeAlias { .. } => {
                    mod_items.entry("common".to_string()).or_default().push(item);
                }
                Item::GlobalVar {
                    name,
                    ty,
                    init,
                    is_extern: _,
                    is_static,
                } => {
                    if is_static {
                        mod_items
                            .entry(paired_mod.clone())
                            .or_default()
                            .push(Item::GlobalVar {
                                name,
                                ty,
                                init,
                                is_extern: false,
                                is_static: true,
                            });
                    } else {
                        shared_globals.entry(name).or_insert((ty, init));
                    }
                }
            }
        }
    }

    // 2. Distribute source (.cpp) items
    for ((_, prog), (_, mname)) in parsed_sources.into_iter().zip(source_mod_names.iter()) {
        for item in prog.items {
            match item {
                Item::Struct(s) => {
                    if s.is_forward_decl {
                        forward_decls_set.insert(s.name);
                        continue;
                    }
                    struct_owner.insert(s.name.clone(), mname.clone());
                    mod_items
                        .entry(mname.clone())
                        .or_default()
                        .push(Item::Struct(s));
                }
                Item::Impl(mut imp) => {
                    for m in &mut imp.methods {
                        if let Some(defs) = header_method_defaults.get(&(imp.target.clone(), m.name.clone())) {
                            for (p, def_opt) in m.params.iter_mut().zip(defs.iter()) {
                                if p.default_val.is_none() {
                                    p.default_val = def_opt.clone();
                                }
                            }
                        }
                    }
                    // Keep out-of-line methods in the `.cpp` module where they are defined
                    // (except if the struct is owned by the same module, which is already `mname`
                    // unless split across multiple `.cpp` files).
                    mod_items.entry(mname.clone()).or_default().push(Item::Impl(imp));
                }
                Item::GlobalVar {
                    name,
                    ty,
                    init,
                    is_extern,
                    is_static,
                } => {
                    if let Some(rest) = name.strip_prefix("__static_field__") {
                        if let Some((cls, fld)) = rest.split_once("__") {
                            out_of_line_static_fields
                                .entry(cls.to_string())
                                .or_default()
                                .push(StaticField {
                                    name: fld.to_string(),
                                    ty,
                                    init,
                                });
                            continue;
                        }
                    }
                    if is_static {
                        mod_items
                            .entry(mname.clone())
                            .or_default()
                            .push(Item::GlobalVar {
                                name,
                                ty,
                                init,
                                is_extern: false,
                                is_static: true,
                            });
                    } else if !is_extern {
                        // Defining declaration overrides header `extern` placeholder
                        shared_globals.insert(name, (ty, init));
                    } else {
                        shared_globals.entry(name).or_insert((ty, init));
                    }
                }
                other => {
                    mod_items.entry(mname.clone()).or_default().push(other);
                }
            }
        }
    }

    // Attach out-of-line static fields (e.g. `int Worker::count = 0;`) to their structs
    if !out_of_line_static_fields.is_empty() {
        for items in mod_items.values_mut() {
            for it in items.iter_mut() {
                if let Item::Struct(s) = it {
                    if let Some(extra) = out_of_line_static_fields.remove(&s.name) {
                        for sf in extra {
                            if !s.static_fields.iter().any(|existing| existing.name == sf.name) {
                                s.static_fields.push(sf);
                            }
                        }
                    }
                }
            }
        }
    }

    // Emit all shared globals into `common`
    for (gname, (gty, ginit)) in &shared_globals {
        mod_items
            .entry("common".to_string())
            .or_default()
            .push(Item::GlobalVar {
                name: gname.clone(),
                ty: gty.clone(),
                init: ginit.clone(),
                is_extern: false,
                is_static: false,
            });
    }

    let mut fdecls: Vec<String> = forward_decls_set.into_iter().collect();
    fdecls.sort();
    analysis.forward_decls = fdecls;

    // Remove empty non-main modules (e.g. empty `common`)
    let has_common = mod_items.get("common").is_some_and(|v| !v.is_empty());
    if !has_common {
        mod_items.remove("common");
    }

    // Build project-wide SymbolTable from all public/shared items
    let mut project_items: Vec<Item> = Vec::new();
    let mut global_poly_roots: HashSet<String> = HashSet::new();
    let mut global_variadic_fns: HashSet<String> = HashSet::new();

    for items in mod_items.values() {
        for it in items {
            match it {
                Item::Function(f) if f.is_static => {}
                Item::Struct(s) => {
                    if let Some(ref r) = s.poly_root {
                        global_poly_roots.insert(r.clone());
                    }
                    project_items.push(it.clone());
                }
                Item::Function(f) => {
                    if f.is_variadic {
                        global_variadic_fns.insert(f.name.clone());
                    }
                    project_items.push(it.clone());
                }
                _ => project_items.push(it.clone()),
            }
        }
    }

    let mut project_program = Program {
        items: project_items,
    };
    cpp_lowering::lower_cpp_for_rust(&mut project_program);
    let project_syms = SymbolTable::from_program(&project_program);
    normalize::normalize_program(&mut project_program, &project_syms);
    let project_syms = SymbolTable::from_program(&project_program);

    let mut all_structs: HashMap<String, StructDef> = HashMap::new();
    for it in &project_program.items {
        if let Item::Struct(s) = it {
            if let Some(ref r) = s.poly_root {
                global_poly_roots.insert(r.clone());
            }
            all_structs.insert(s.name.clone(), s.clone());
        }
    }

    let shared_global_types: HashMap<String, Type> = shared_globals
        .iter()
        .map(|(k, (t, _))| (k.clone(), t.clone()))
        .collect();

    // Ensure main.rs exists even if user uploaded only libraries/headers
    if !mod_items.contains_key("main") {
        mod_items.insert(
            "main".to_string(),
            vec![Item::Function(FunctionDef {
                name: "main".to_string(),
                receiver: Receiver::None,
                params: Vec::new(),
                return_type: Type::Void,
                body: Vec::new(),
                is_pub: false,
                is_const_method: false,
                is_constructor: false,
                is_move_ctor: false,
                is_virtual: false,
                is_override: false,
                template_params: Vec::new(),
                lifetime_params: Vec::new(),
                is_variadic: false,
                is_c_variadic: false,
                is_coroutine: false,
                operator_op: None,
                conv_target: None,
                is_static: false,
                is_inline: false,
                is_extern: false,
                is_test: false,
                test_suite: None,
            })],
        );
    }

    let all_mod_names: Vec<String> = mod_items.keys().cloned().collect();
    let non_main_mods: Vec<String> = all_mod_names
        .iter()
        .filter(|m| m.as_str() != "main")
        .cloned()
        .collect();
    analysis.modules = all_mod_names.clone();

    let mut out_files: Vec<ProjectFile> = Vec::new();

    // Cargo.toml (Cargo package names allow [a-z0-9_-] and cannot start with a digit or `r#`)
    let pkg_name = {
        let mut s: String = project_name
            .to_ascii_lowercase()
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        s = s.trim_matches('_').to_string();
        if s.is_empty() || s.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
            format!("oxide_{}", s)
        } else {
            s
        }
    };
    out_files.push(ProjectFile {
        path: "Cargo.toml".to_string(),
        content: format!(
            "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            pkg_name
        ),
    });

    // Generate each module file
    for (mname, items) in mod_items {
        let mut prog = Program { items };

        // Module-local symbol table = project_syms + this module's static functions
        let mut mod_syms = project_syms.clone();
        for it in &prog.items {
            if let Item::Function(f) = it {
                if f.is_static {
                    mod_syms.functions.insert(
                        f.name.clone(),
                        crate::passes::symbols::FunctionSig {
                            params: f.params.iter().map(|p| p.ty.clone()).collect(),
                            defaults: f.params.iter().map(|p| p.default_val.clone()).collect(),
                            return_type: f.return_type.clone(),
                            receiver: f.receiver,
                            is_c_variadic: f.is_c_variadic,
                        },
                    );
                }
            }
        }

        let mut mod_globals = shared_global_types.clone();
        for it in &prog.items {
            if let Item::GlobalVar {
                name,
                ty,
                is_static: true,
                ..
            } = it
            {
                mod_globals.insert(name.clone(), ty.clone());
            }
        }

        // Propagate cross-module poly_root & inherited fields onto structs in this module
        for it in &mut prog.items {
            if let Item::Struct(s) = it {
                if let Some(lowered_s) = all_structs.get(&s.name) {
                    s.is_polymorphic = lowered_s.is_polymorphic;
                    s.poly_root = lowered_s.poly_root.clone();
                    s.fields = lowered_s.fields.clone();
                }
            }
        }

        cpp_lowering::lower_cpp_for_rust_with_structs(&mut prog, &all_structs);
        normalize::normalize_program(&mut prog, &mod_syms);
        mutability::infer_mutability(&mut prog, &mod_syms);
        // Refresh mod_syms with any synthesized default constructors
        let local_syms = SymbolTable::from_program(&prog);
        for (k, v) in local_syms.structs {
            mod_syms.structs.insert(k, v);
        }
        for (k, v) in local_syms.methods {
            mod_syms.methods.insert(k, v);
        }
        for (k, v) in local_syms.functions {
            mod_syms.functions.insert(k, v);
        }

        let is_main = mname == "main";
        let use_mods: Vec<String> = non_main_mods
            .iter()
            .filter(|m| m.as_str() != mname.as_str())
            .cloned()
            .collect();

        let mod_opts = RustModuleOptions {
            is_module: true,
            is_main_module: is_main,
            mod_decls: if is_main { &non_main_mods } else { &[] },
            use_modules: &use_mods,
            shared_globals: Some(&mod_globals),
            global_poly_roots: Some(&global_poly_roots),
            global_variadic_fns: Some(&global_variadic_fns),
            strict_safe: opts.strict_safe_rust,
        };
        let code = generate_rust_module(&prog, &mod_syms, &mod_opts);
        let rel_path = if is_main {
            "src/main.rs".to_string()
        } else {
            format!("src/{}.rs", sanitize_rust_ident(&mname))
        };
        out_files.push(ProjectFile {
            path: rel_path,
            content: code,
        });
    }

    // Order output files cleanly: Cargo.toml, src/main.rs, src/common.rs, then alphabetical
    out_files.sort_by(|a, b| {
        let rank = |p: &str| match p {
            "Cargo.toml" => 0,
            "src/main.rs" => 1,
            "src/common.rs" => 2,
            _ => 3,
        };
        rank(&a.path)
            .cmp(&rank(&b.path))
            .then_with(|| a.path.cmp(&b.path))
    });

    Ok(ProjectTranspileResult {
        files: out_files,
        analysis,
        total_us: elapsed_us(t0),
    })
}

/// Returns `true` when `lang` supports multi-file project transpilation.
pub fn is_supported_project_lang(lang: Language) -> bool {
    matches!(lang, Language::Cpp | Language::Rust)
}

pub fn is_rust_ext(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(".rs")
}

/// Detects whether a collection of project files is C++ or Rust.
pub fn detect_project_language(input_files: &[ProjectFile]) -> Option<Language> {
    if input_files
        .iter()
        .any(|f| is_header_ext(&f.path) || is_source_ext(&f.path))
    {
        Some(Language::Cpp)
    } else if input_files.iter().any(|f| is_rust_ext(&f.path)) {
        Some(Language::Rust)
    } else {
        None
    }
}

/// Recursively collects `.rs` files (and `Cargo.toml`) under `dir` relative to `root`.
pub fn collect_rust_project_dir_files(root: &Path, dir: &Path, out: &mut Vec<ProjectFile>) {
    let defaults = ["target".to_string(), ".git".to_string(), "node_modules".to_string(), "build".to_string()];
    collect_rust_project_dir_files_with_ignores(root, dir, &defaults, out);
}

/// Recursively collects `.rs` files while skipping `ignore_dirs`.
pub fn collect_rust_project_dir_files_with_ignores(
    root: &Path,
    dir: &Path,
    ignore_dirs: &[String],
    out: &mut Vec<ProjectFile>,
) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.filter_map(|e| e.ok().map(|x| x.path())).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            let dname = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if ignore_dirs.iter().any(|ig| ig == dname) {
                continue;
            }
            collect_rust_project_dir_files_with_ignores(root, &p, ignore_dirs, out);
        } else if p.is_file() {
            let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if is_rust_ext(fname) {
                if let (Ok(rel), Ok(content)) = (p.strip_prefix(root), fs::read_to_string(&p)) {
                    out.push(ProjectFile {
                        path: rel.to_string_lossy().replace('\\', "/"),
                        content,
                    });
                }
            }
        }
    }
}

/// Returns `true` when `dir` represents a multi-file Rust crate/project.
pub fn is_multifile_rust_dir(dir: &Path) -> bool {
    let mut files = Vec::new();
    collect_rust_project_dir_files(dir, dir, &mut files);
    if files.len() < 2 {
        return false;
    }
    if dir.join("Cargo.toml").is_file() || dir.join("src").join("main.rs").is_file() {
        return true;
    }
    files.iter().any(|f| {
        f.content.lines().any(|line| {
            let t = line.trim();
            (t.starts_with("mod ") || t.starts_with("pub mod ")) && t.ends_with(';')
        })
    })
}

/// Filters `.rs` project files, normalizes relative paths, and strips shared top/src directory prefixes.
pub fn normalize_rust_project_files(input_files: &[ProjectFile]) -> Vec<ProjectFile> {
    let raw_rs: Vec<(String, String)> = input_files
        .iter()
        .map(|f| (normalize_rel_path(&f.path), f.content.clone()))
        .filter(|(p, _)| is_rust_ext(p))
        .collect();
    let stripped = strip_common_top_dir(&raw_rs);
    if stripped.len() > 1 && stripped.iter().all(|f| f.path.starts_with("src/")) {
        stripped
            .into_iter()
            .map(|f| ProjectFile {
                path: f.path.strip_prefix("src/").unwrap_or(&f.path).to_string(),
                content: f.content,
            })
            .collect()
    } else {
        stripped
    }
}

fn rust_file_to_module_name(path: &str) -> String {
    let norm = normalize_rel_path(path);
    let trimmed = norm.strip_prefix("src/").unwrap_or(&norm);
    if trimmed == "main.rs" || trimmed == "lib.rs" {
        return "main".to_string();
    }
    if let Some(dir) = trimmed.strip_suffix("/mod.rs") {
        return sanitize_cpp_ident(&dir.replace('/', "_"));
    }
    let stem = trimmed.strip_suffix(".rs").unwrap_or(trimmed);
    sanitize_cpp_ident(&stem.replace('/', "_"))
}

fn scan_rust_mod_and_use_deps(
    src: &str,
    known_mods: &HashSet<String>,
) -> (Vec<String>, Vec<String>) {
    let mut deps: Vec<String> = Vec::new();
    let mut usings: Vec<String> = Vec::new();

    for raw_line in src.lines() {
        let line = raw_line.split("//").next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let rest = line.strip_prefix("pub ").unwrap_or(line).trim();
        if let Some(m) = rest.strip_prefix("mod ") {
            if let Some(name) = m.strip_suffix(';') {
                let name = name.trim();
                if known_mods.contains(name) && !deps.iter().any(|d| d == name) {
                    deps.push(name.to_string());
                }
            }
        } else if let Some(u) = rest.strip_prefix("use ") {
            let u = u.trim_end_matches(';').trim();
            let u = u
                .strip_prefix("crate::")
                .or_else(|| u.strip_prefix("self::"))
                .unwrap_or(u);
            if let Some((first, tail)) = u.split_once("::") {
                let first = first.trim();
                if known_mods.contains(first) {
                    if !deps.iter().any(|d| d == first) {
                        deps.push(first.to_string());
                    }
                    let mod_id = sanitize_cpp_ident(first);
                    if let Some(inner) = tail.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                        for part in inner.split(',') {
                            let item = part.trim();
                            if !item.is_empty() && item != "*" && item != "self" {
                                usings.push(format!("using {}::{};", mod_id, sanitize_cpp_ident(item)));
                            }
                        }
                    } else if !tail.contains('*') && !tail.contains("::") {
                        usings.push(format!("using {}::{};", mod_id, sanitize_cpp_ident(tail.trim())));
                    }
                }
            }
        }
    }
    (deps, usings)
}

fn rewrite_rust_module_type(ty: &mut Type, known_mods: &HashSet<String>, known_types: &HashSet<String>) {
    match ty {
        Type::Named(n) => {
            let cleaned = n
                .strip_prefix("crate::")
                .or_else(|| n.strip_prefix("self::"))
                .or_else(|| n.strip_prefix("super::"))
                .unwrap_or(n);
            if let Some((m, rest)) = cleaned.split_once("::") {
                if known_mods.contains(m) && known_types.contains(rest) {
                    *n = rest.to_string();
                    return;
                }
            }
            if cleaned != n.as_str() {
                *n = cleaned.to_string();
            }
        }
        Type::GenericNamed(name, args) => {
            let cleaned = name
                .strip_prefix("crate::")
                .or_else(|| name.strip_prefix("self::"))
                .or_else(|| name.strip_prefix("super::"))
                .unwrap_or(name);
            if let Some((m, rest)) = cleaned.split_once("::") {
                if known_mods.contains(m) && known_types.contains(rest) {
                    *name = rest.to_string();
                }
            }
            for a in args {
                rewrite_rust_module_type(a, known_mods, known_types);
            }
        }
        Type::Vec(t)
        | Type::Option(t)
        | Type::BTreeSet(t)
        | Type::HashSet(t)
        | Type::Deque(t)
        | Type::Stack(t)
        | Type::PriorityQueue(t)
        | Type::Queue(t)
        | Type::SharedPtr(t)
        | Type::UniquePtr(t)
        | Type::RValRef(t)
        | Type::MaybeUninit(t)
        | Type::Ref { inner: t, .. }
        | Type::RawPtr { inner: t, .. } => rewrite_rust_module_type(t, known_mods, known_types),
        Type::Array(t, _) => rewrite_rust_module_type(t, known_mods, known_types),
        Type::HashMap(k, v) | Type::BTreeMap(k, v) | Type::Result(k, v) => {
            rewrite_rust_module_type(k, known_mods, known_types);
            rewrite_rust_module_type(v, known_mods, known_types);
        }
        Type::Tuple(ts) | Type::Variant(ts) => {
            for t in ts {
                rewrite_rust_module_type(t, known_mods, known_types);
            }
        }
        Type::FnPtr { params, ret } | Type::FnType { params, ret } => {
            for p in params {
                rewrite_rust_module_type(p, known_mods, known_types);
            }
            rewrite_rust_module_type(ret, known_mods, known_types);
        }
        _ => {}
    }
}

fn strip_mod_prefix(s: &str, known_mods: &HashSet<String>, known_types: &HashSet<String>) -> String {
    let cleaned = s
        .strip_prefix("crate::")
        .or_else(|| s.strip_prefix("self::"))
        .or_else(|| s.strip_prefix("super::"))
        .unwrap_or(s);
    if let Some((m, rest)) = cleaned.split_once("::") {
        if known_mods.contains(m) {
            let head = rest.split("::").next().unwrap_or(rest);
            if known_types.contains(head) {
                return rest.to_string();
            }
        }
    }
    cleaned.to_string()
}

fn rewrite_rust_module_expr(expr: &mut Expr, known_mods: &HashSet<String>, known_types: &HashSet<String>) {
    match expr {
        Expr::StaticCall { ty, args, .. } => {
            *ty = strip_mod_prefix(ty, known_mods, known_types);
            for a in args {
                rewrite_rust_module_expr(a, known_mods, known_types);
            }
        }
        Expr::EnumVariant { enum_name, args, .. } => {
            *enum_name = strip_mod_prefix(enum_name, known_mods, known_types);
            for a in args {
                rewrite_rust_module_expr(a, known_mods, known_types);
            }
        }
        Expr::StructLit { name, fields } => {
            *name = strip_mod_prefix(name, known_mods, known_types);
            for (_, v) in fields {
                rewrite_rust_module_expr(v, known_mods, known_types);
            }
        }
        Expr::StructVariantLit {
            enum_name, fields, ..
        } => {
            *enum_name = strip_mod_prefix(enum_name, known_mods, known_types);
            for (_, v) in fields {
                rewrite_rust_module_expr(v, known_mods, known_types);
            }
        }
        Expr::Binary { left, right, .. } => {
            rewrite_rust_module_expr(left, known_mods, known_types);
            rewrite_rust_module_expr(right, known_mods, known_types);
        }
        Expr::Unary { operand, .. } => rewrite_rust_module_expr(operand, known_mods, known_types),
        Expr::Cast { expr: e, ty } => {
            rewrite_rust_module_expr(e, known_mods, known_types);
            rewrite_rust_module_type(ty, known_mods, known_types);
        }
        Expr::Call { func, args } => {
            rewrite_rust_module_expr(func, known_mods, known_types);
            for a in args {
                rewrite_rust_module_expr(a, known_mods, known_types);
            }
        }
        Expr::MethodCall { receiver, args, .. } => {
            rewrite_rust_module_expr(receiver, known_mods, known_types);
            for a in args {
                rewrite_rust_module_expr(a, known_mods, known_types);
            }
        }
        Expr::FieldAccess { object, .. } | Expr::AddrOf(object) | Expr::Move(object) => {
            rewrite_rust_module_expr(object, known_mods, known_types);
        }
        Expr::Index { object, index } => {
            rewrite_rust_module_expr(object, known_mods, known_types);
            rewrite_rust_module_expr(index, known_mods, known_types);
        }
        Expr::VecLit { elements, repeat } => {
            for e in elements {
                rewrite_rust_module_expr(e, known_mods, known_types);
            }
            if let Some((v, c)) = repeat {
                rewrite_rust_module_expr(v, known_mods, known_types);
                rewrite_rust_module_expr(c, known_mods, known_types);
            }
        }
        Expr::TupleLit(elems) | Expr::Format { args: elems, .. } => {
            for e in elems {
                rewrite_rust_module_expr(e, known_mods, known_types);
            }
        }
        Expr::SomeExpr(val)
        | Expr::BoxNew(val)
        | Expr::Try(val)
        | Expr::OkExpr(val)
        | Expr::ErrExpr(val) => {
            rewrite_rust_module_expr(val, known_mods, known_types);
        }
        Expr::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            rewrite_rust_module_expr(cond, known_mods, known_types);
            rewrite_rust_module_expr(then_expr, known_mods, known_types);
            rewrite_rust_module_expr(else_expr, known_mods, known_types);
        }
        Expr::Lambda {
            params,
            return_type,
            body,
            ..
        } => {
            for p in params {
                rewrite_rust_module_type(&mut p.ty, known_mods, known_types);
            }
            rewrite_rust_module_type(return_type, known_mods, known_types);
            for s in body {
                rewrite_rust_module_stmt(s, known_mods, known_types);
            }
        }
        _ => {}
    }
}

fn rewrite_rust_module_stmt(stmt: &mut Stmt, known_mods: &HashSet<String>, known_types: &HashSet<String>) {
    match stmt {
        Stmt::VarDecl { ty, init, .. } => {
            rewrite_rust_module_type(ty, known_mods, known_types);
            if let Some(e) = init {
                rewrite_rust_module_expr(e, known_mods, known_types);
            }
        }
        Stmt::Assign { target, value, .. } => {
            rewrite_rust_module_expr(target, known_mods, known_types);
            rewrite_rust_module_expr(value, known_mods, known_types);
        }
        Stmt::ExprStmt(e) | Stmt::TailExpr(e) => {
            rewrite_rust_module_expr(e, known_mods, known_types);
        }
        Stmt::Return(Some(e)) => rewrite_rust_module_expr(e, known_mods, known_types),
        Stmt::If {
            cond,
            then_branch,
            else_branch,
        } => {
            rewrite_rust_module_expr(cond, known_mods, known_types);
            for s in then_branch {
                rewrite_rust_module_stmt(s, known_mods, known_types);
            }
            if let Some(eb) = else_branch {
                for s in eb {
                    rewrite_rust_module_stmt(s, known_mods, known_types);
                }
            }
        }
        Stmt::IfLetSome {
            expr,
            then_branch,
            else_branch,
            ..
        }
        | Stmt::IfLet {
            expr,
            then_branch,
            else_branch,
            ..
        } => {
            rewrite_rust_module_expr(expr, known_mods, known_types);
            for s in then_branch {
                rewrite_rust_module_stmt(s, known_mods, known_types);
            }
            if let Some(eb) = else_branch {
                for s in eb {
                    rewrite_rust_module_stmt(s, known_mods, known_types);
                }
            }
        }
        Stmt::While { cond, body } => {
            rewrite_rust_module_expr(cond, known_mods, known_types);
            for s in body {
                rewrite_rust_module_stmt(s, known_mods, known_types);
            }
        }
        Stmt::WhileLetSome { expr, body, .. } => {
            rewrite_rust_module_expr(expr, known_mods, known_types);
            for s in body {
                rewrite_rust_module_stmt(s, known_mods, known_types);
            }
        }
        Stmt::ForRange {
            start, end, body, ..
        } => {
            rewrite_rust_module_expr(start, known_mods, known_types);
            rewrite_rust_module_expr(end, known_mods, known_types);
            for s in body {
                rewrite_rust_module_stmt(s, known_mods, known_types);
            }
        }
        Stmt::ForEach { iterable, body, .. } => {
            rewrite_rust_module_expr(iterable, known_mods, known_types);
            for s in body {
                rewrite_rust_module_stmt(s, known_mods, known_types);
            }
        }
        Stmt::Loop { body } | Stmt::Block(body) => {
            for s in body {
                rewrite_rust_module_stmt(s, known_mods, known_types);
            }
        }
        Stmt::Match { expr, arms } => {
            rewrite_rust_module_expr(expr, known_mods, known_types);
            for arm in arms {
                if let Some(g) = &mut arm.guard {
                    rewrite_rust_module_expr(g, known_mods, known_types);
                }
                for s in &mut arm.body {
                    rewrite_rust_module_stmt(s, known_mods, known_types);
                }
            }
        }
        Stmt::Print { args, .. } => {
            for a in args {
                rewrite_rust_module_expr(a, known_mods, known_types);
            }
        }
        _ => {}
    }
}

fn rewrite_rust_module_program(prog: &mut Program, known_mods: &HashSet<String>, known_types: &HashSet<String>) {
    for item in &mut prog.items {
        match item {
            Item::Struct(s) => {
                for f in &mut s.fields {
                    rewrite_rust_module_type(&mut f.ty, known_mods, known_types);
                    if let Some(e) = &mut f.default_init {
                        rewrite_rust_module_expr(e, known_mods, known_types);
                    }
                }
            }
            Item::Enum(e) => {
                for v in &mut e.variants {
                    match &mut v.fields {
                        EnumVariantKind::Tuple(ts) => {
                            for t in ts {
                                rewrite_rust_module_type(t, known_mods, known_types);
                            }
                        }
                        EnumVariantKind::Struct(fs) => {
                            for f in fs {
                                rewrite_rust_module_type(&mut f.ty, known_mods, known_types);
                            }
                        }
                        EnumVariantKind::Unit => {}
                    }
                }
            }
            Item::Impl(imp) => {
                imp.target = strip_mod_prefix(&imp.target, known_mods, known_types);
                for m in &mut imp.methods {
                    for p in &mut m.params {
                        rewrite_rust_module_type(&mut p.ty, known_mods, known_types);
                    }
                    rewrite_rust_module_type(&mut m.return_type, known_mods, known_types);
                    for s in &mut m.body {
                        rewrite_rust_module_stmt(s, known_mods, known_types);
                    }
                }
            }
            Item::Function(f) => {
                for p in &mut f.params {
                    rewrite_rust_module_type(&mut p.ty, known_mods, known_types);
                }
                rewrite_rust_module_type(&mut f.return_type, known_mods, known_types);
                for s in &mut f.body {
                    rewrite_rust_module_stmt(s, known_mods, known_types);
                }
            }
            Item::Const(c) => {
                rewrite_rust_module_type(&mut c.ty, known_mods, known_types);
                rewrite_rust_module_expr(&mut c.value, known_mods, known_types);
            }
            Item::TypeAlias { ty, .. } => rewrite_rust_module_type(ty, known_mods, known_types),
            Item::GlobalVar { ty, init, .. } => {
                rewrite_rust_module_type(ty, known_mods, known_types);
                rewrite_rust_module_expr(init, known_mods, known_types);
            }
        }
    }
}

/// Transpiles a multi-file Rust project into a modular CMake C++17/20/23 project.
pub fn transpile_rust_project(
    project_name: &str,
    input_files: &[ProjectFile],
    cpp_std: &str,
    emit_header_comment: bool,
) -> Result<ProjectTranspileResult, TranspileError> {
    let opts = crate::TranspileOptions {
        cpp_std: cpp_std.to_string(),
        emit_header_comment,
        ..crate::TranspileOptions::default()
    };
    transpile_rust_project_with_options(project_name, input_files, &opts)
}

/// Transpiles a multi-file Rust project with full `TranspileOptions`.
pub fn transpile_rust_project_with_options(
    project_name: &str,
    input_files: &[ProjectFile],
    opts: &crate::TranspileOptions,
) -> Result<ProjectTranspileResult, TranspileError> {
    let cpp_std = opts.cpp_std.as_str();
    let emit_header_comment = opts.emit_header_comment;
    let t0 = start_timer();
    let files = normalize_rust_project_files(input_files);
    if files.is_empty() {
        return Err(TranspileError::new(
            "project",
            "No Rust (.rs) files found in project",
            None,
        ));
    }

    let mut analysis = ProjectAnalysis::default();
    let mut mod_map: BTreeMap<String, Program> = BTreeMap::new();
    let mut file_to_mod: HashMap<String, String> = HashMap::new();
    let mut mod_to_file: HashMap<String, String> = HashMap::new();
    let mut raw_sources: HashMap<String, &str> = HashMap::new();

    for f in &files {
        let mname = rust_file_to_module_name(&f.path);
        file_to_mod.insert(f.path.clone(), mname.clone());
        mod_to_file.entry(mname.clone()).or_insert_with(|| f.path.clone());
        raw_sources.insert(mname.clone(), f.content.as_str());
        let prog = parse_rust(&f.content)?;
        let entry = mod_map.entry(mname).or_insert_with(|| Program { items: Vec::new() });
        entry.items.extend(prog.items);
    }

    let known_mods: HashSet<String> = mod_map.keys().cloned().collect();
    let mut known_types: HashSet<String> = HashSet::new();
    for prog in mod_map.values() {
        for it in &prog.items {
            match it {
                Item::Struct(s) => {
                    known_types.insert(s.name.clone());
                }
                Item::Enum(e) => {
                    known_types.insert(e.name.clone());
                }
                _ => {}
            }
        }
    }

    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    let mut mod_deps: HashMap<String, Vec<String>> = HashMap::new();
    let mut mod_usings: HashMap<String, Vec<String>> = HashMap::new();
    let mut node_list = Vec::new();
    for (mname, src) in &raw_sources {
        let fpath = mod_to_file.get(mname).cloned().unwrap_or_else(|| mname.clone());
        node_list.push(fpath.clone());
        let (deps, usings) = scan_rust_mod_and_use_deps(src, &known_mods);
        let mut dep_paths = Vec::new();
        for d in &deps {
            if let Some(dp) = mod_to_file.get(d) {
                analysis.includes.push(DependencyEdge {
                    from: fpath.clone(),
                    to: dp.clone(),
                });
                dep_paths.push(dp.clone());
            }
        }
        adj.insert(fpath, dep_paths);
        mod_deps.insert(mname.clone(), deps);
        let filtered_usings: Vec<String> = usings
            .into_iter()
            .filter(|u| {
                let item = u
                    .rsplit("::")
                    .next()
                    .unwrap_or("")
                    .trim_end_matches(';');
                !known_types.contains(item)
            })
            .collect();
        mod_usings.insert(mname.clone(), filtered_usings);
    }
    analysis.circular_deps = detect_cycles(&node_list, &adj);

    // Rewrite module prefixes and merge cross-module impl blocks onto struct/enum owner module
    let mut type_owner: HashMap<String, String> = HashMap::new();
    for (mname, prog) in &mut mod_map {
        rewrite_rust_module_program(prog, &known_mods, &known_types);
        for it in &prog.items {
            if let Item::Struct(s) = it {
                type_owner.insert(s.name.clone(), mname.clone());
            } else if let Item::Enum(e) = it {
                type_owner.insert(e.name.clone(), mname.clone());
            }
        }
    }

    let mut moved_impls: Vec<(String, Item)> = Vec::new();
    for (mname, prog) in &mut mod_map {
        let mut kept = Vec::new();
        for it in prog.items.drain(..) {
            if let Item::Impl(ref imp) = it {
                if let Some(owner) = type_owner.get(&imp.target) {
                    if owner != mname {
                        moved_impls.push((owner.clone(), it));
                        continue;
                    }
                }
            }
            kept.push(it);
        }
        prog.items = kept;
    }
    for (owner, it) in moved_impls {
        if let Some(prog) = mod_map.get_mut(&owner) {
            prog.items.push(it);
        }
    }

    if !opts.type_mappings.is_empty() {
        for prog in mod_map.values_mut() {
            crate::passes::config_pass::apply_type_mappings(prog, &opts.type_mappings);
        }
    }
    if opts.naming_style == crate::config::NamingStyle::Idiomatic {
        let refs: Vec<&Program> = mod_map.values().collect();
        let plan = crate::passes::naming::RenamePlan::from_programs(&refs, Language::Cpp);
        for prog in mod_map.values_mut() {
            plan.apply(prog);
        }
    }

    // Build project-wide SymbolTable
    let mut combined = Program { items: Vec::new() };
    let mut pub_fn_counts: HashMap<String, usize> = HashMap::new();
    for (mname, prog) in &mod_map {
        for it in &prog.items {
            combined.items.push(it.clone());
            if mname != "main" {
                match it {
                    Item::Function(f) if f.is_pub && f.name != "main" => {
                        *pub_fn_counts.entry(f.name.clone()).or_insert(0) += 1;
                    }
                    Item::Const(c) => {
                        *pub_fn_counts.entry(c.name.clone()).or_insert(0) += 1;
                    }
                    _ => {}
                }
            }
        }
    }
    let unique_pub_fns: HashSet<String> = pub_fn_counts
        .into_iter()
        .filter(|(_, c)| *c == 1)
        .map(|(n, _)| n)
        .collect();

    let project_syms = SymbolTable::from_program(&combined);
    let mut ordered_mods: Vec<String> = mod_map.keys().cloned().collect();
    ordered_mods.sort();
    analysis.modules = ordered_mods.clone();

    let non_main_mods: Vec<String> = ordered_mods
        .iter()
        .filter(|m| m.as_str() != "main")
        .cloned()
        .collect();
    let all_non_main_headers: Vec<String> = non_main_mods
        .iter()
        .map(|m| format!("oxide_mods/{}.h", sanitize_cpp_ident(m)))
        .collect();

    for prog in mod_map.values_mut() {
        normalize::normalize_program(prog, &project_syms);
    }

    let prog_refs: Vec<&Program> = mod_map.values().collect();
    let common_hdr = generate_cpp_common_header(&prog_refs, &project_syms, cpp_std, emit_header_comment);

    let std_num = match cpp_std.to_ascii_lowercase().as_str() {
        "c++17" | "17" => "17",
        "c++23" | "23" => "23",
        _ => "20",
    };
    let cmake_name: String = project_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
        .collect();
    let cmake_name = if cmake_name.is_empty() { "oxide_project" } else { &cmake_name };

    let mut out_files = Vec::new();
    let mut cpp_sources_list = Vec::new();

    for (mname, prog) in &mod_map {
        let is_main = mname == "main";
        let mod_ident = sanitize_cpp_ident(mname);
        let header_includes: Vec<String> = mod_deps
            .get(mname)
            .map(|ds| {
                ds.iter()
                    .filter(|d| d.as_str() != mname.as_str() && d.as_str() != "main")
                    .map(|d| format!("oxide_mods/{}.h", sanitize_cpp_ident(d)))
                    .collect()
            })
            .unwrap_or_default();
        let cpp_includes: Vec<String> = all_non_main_headers
            .iter()
            .filter(|h| *h != &format!("oxide_mods/{}.h", mod_ident))
            .cloned()
            .collect();
        let usings = mod_usings.get(mname).cloned().unwrap_or_default();

        let (hdr_opt, cpp_code) = generate_cpp_module_pair(
            mname,
            prog,
            &project_syms,
            &header_includes,
            &cpp_includes,
            &unique_pub_fns,
            &usings,
            is_main,
            cpp_std,
            emit_header_comment,
        );
        if let Some(hdr_code) = hdr_opt {
            out_files.push(ProjectFile {
                path: format!("include/oxide_mods/{}.h", mod_ident),
                content: hdr_code,
            });
        }
        let cpp_rel = if is_main {
            "src/main.cpp".to_string()
        } else {
            format!("src/{}.cpp", mod_ident)
        };
        cpp_sources_list.push(cpp_rel.clone());
        out_files.push(ProjectFile {
            path: cpp_rel,
            content: cpp_code,
        });
    }

    out_files.push(ProjectFile {
        path: "include/oxide_common.h".to_string(),
        content: common_hdr,
    });
    out_files.push(ProjectFile {
        path: "CMakeLists.txt".to_string(),
        content: format!(
            "cmake_minimum_required(VERSION 3.16)\nproject({} LANGUAGES CXX)\nset(CMAKE_CXX_STANDARD {})\nset(CMAKE_CXX_STANDARD_REQUIRED ON)\n\nadd_executable({}\n    {}\n)\ntarget_include_directories({} PRIVATE include)\n",
            cmake_name,
            std_num,
            cmake_name,
            cpp_sources_list.join("\n    "),
            cmake_name,
        ),
    });

    out_files.sort_by(|a, b| {
        let rank = |p: &str| match p {
            "CMakeLists.txt" => 0,
            "src/main.cpp" => 1,
            "include/oxide_common.h" => 2,
            _ if p.starts_with("include/") => 3,
            _ => 4,
        };
        rank(&a.path)
            .cmp(&rank(&b.path))
            .then_with(|| a.path.cmp(&b.path))
    });

    Ok(ProjectTranspileResult {
        files: out_files,
        analysis,
        total_us: elapsed_us(t0),
    })
}

/// Dumps IR for a Rust project file (or all files) cleanly.
pub fn dump_rust_project_file_ir(
    input_files: &[ProjectFile],
    active_path: Option<&str>,
) -> Result<String, TranspileError> {
    let files = normalize_rust_project_files(input_files);
    if files.is_empty() {
        return Err(TranspileError::new(
            "project",
            "No Rust (.rs) files found in project",
            None,
        ));
    }

    let active_norm = active_path.map(normalize_rel_path);
    let matched: Vec<&ProjectFile> = if let Some(ref target) = active_norm {
        let stripped = target.strip_prefix("src/").unwrap_or(target);
        let exact: Vec<&ProjectFile> = files
            .iter()
            .filter(|f| {
                f.path == *target
                    || f.path == stripped
                    || f.path.ends_with(&format!("/{}", stripped))
            })
            .collect();
        if exact.is_empty() {
            files.iter().collect()
        } else {
            exact
        }
    } else {
        files.iter().collect()
    };

    let multiple = matched.len() > 1;
    let mut sections = Vec::with_capacity(matched.len());
    for f in matched {
        let mut prog = parse_rust(&f.content)?;
        crate::passes::run_passes(&mut prog, Language::Cpp);
        let ir = crate::ir::visitor::format_ir(&prog);
        if multiple {
            sections.push(format!("// === {} ===\n{}", f.path, ir));
        } else {
            sections.push(ir);
        }
    }
    Ok(sections.join("\n"))
}

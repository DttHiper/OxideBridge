use oxide_bridge::config::{discover_config, load_config_file, NamingStyle, ProjectConfig};
use oxide_bridge::diagnostics::Language;
use oxide_bridge::{dump_ir, ffi, server, transpile_with_config, verifier, TranspileOptions};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::time::{Duration, SystemTime};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    println!(
        "OxideBridge v{} - Fast bidirectional C++ <-> Rust transpiler\n\n\
        USAGE:\n\
          oxide-bridge ui [--port <PORT>] [--host <HOST>] [--open]\n\
          oxide-bridge transpile <input> [-o <output>] [--from cpp|rust] [--to rust|cpp] [--cpp-std c++17|c++20|c++23] [--idiomatic-names] [--config <path>] [--verify] [--stats]\n\
          oxide-bridge verify <input> [--from cpp|rust] [--to rust|cpp] [--cpp-std c++17|c++20|c++23] [--idiomatic-names] [--config <path>]\n\
          oxide-bridge batch <input_dir> <output_dir> [--to cpp|rust] [--cpp-std c++17|c++20|c++23] [--idiomatic-names] [--config <path>] [--verify]\n\
          oxide-bridge watch <input> <output> [--to cpp|rust] [--cpp-std c++17|c++20|c++23] [--idiomatic-names] [--verify] [--interval <ms>] [--max-cycles <N>]\n\
          oxide-bridge ffi <input> [-o <output>] [--to rust|c|h] [--lib <name>] [--guard <GUARD>]\n\
          oxide-bridge dump-ir <input> [--from cpp|rust]\n\
          oxide-bridge --help | --version",
        VERSION
    );
}

fn infer_lang(path: &Path) -> Option<Language> {
    path.extension()
        .and_then(|e| e.to_str())
        .and_then(Language::from_extension)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print_help();
        return;
    }
    if args[0] == "--version" || args[0] == "-V" {
        println!("oxide-bridge {}", VERSION);
        return;
    }

    let cmd = args[0].as_str();
    let rest = &args[1..];
    let exit_code = match cmd {
        "ui" => cmd_ui(rest),
        "transpile" => cmd_transpile(rest),
        "verify" => cmd_verify(rest),
        "batch" => cmd_batch(rest),
        "watch" => cmd_watch(rest),
        "ffi" => cmd_ffi(rest),
        "dump-ir" => cmd_dump_ir(rest),
        other => {
            eprintln!("Unknown subcommand '{}'. Use --help for usage.", other);
            1
        }
    };
    if exit_code != 0 {
        process::exit(exit_code);
    }
}

fn resolve_effective_config(
    config_path: Option<&Path>,
    hint_path: Option<&Path>,
) -> Result<ProjectConfig, String> {
    if let Some(p) = config_path {
        load_config_file(p)
    } else {
        Ok(discover_config(hint_path).0)
    }
}

fn load_input_cases(path: &Path) -> Result<Vec<(String, String)>, String> {
    let text = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read inputs file {:?}: {}", path, e))?;
    let mut cases = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        cases.push((format!("line:{}", idx + 1), format!("{}\n", line)));
    }
    Ok(cases)
}

fn print_verify_details(rep: &verifier::VerifyReport) {
    for c in &rep.case_results {
        let tag = if c.passed { "PASS" } else { "FAIL" };
        eprintln!(
            "  [{}] {} (exit {}/{})",
            tag, c.label, c.orig_exit, c.target_exit
        );
    }
    if let Some(ref san) = rep.sanitizer_report {
        eprintln!("[sanitizers] C++: {}", san.cpp_sanitizer_message);
        eprintln!("[sanitizers] Miri: {}", san.miri_message);
    }
}

fn cmd_transpile(args: &[String]) -> i32 {
    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut from: Option<Language> = None;
    let mut to: Option<Language> = None;
    let mut cpp_std_override: Option<String> = None;
    let mut naming_override: Option<NamingStyle> = None;
    let mut strict_override: Option<bool> = None;
    let mut config_path: Option<PathBuf> = None;
    let mut inputs_file: Option<PathBuf> = None;
    let mut fuzz_bounds = false;
    let mut sanitizers = false;
    let mut verify = false;
    let mut stats = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("Missing path after -o");
                    return 1;
                }
                output = Some(PathBuf::from(&args[i]));
            }
            "--from" => {
                i += 1;
                from = args.get(i).and_then(|s| Language::from_str_name(s));
            }
            "--to" => {
                i += 1;
                to = args.get(i).and_then(|s| Language::from_str_name(s));
            }
            "--cpp-std" => {
                i += 1;
                cpp_std_override = args.get(i).cloned();
            }
            "--idiomatic-names" => naming_override = Some(NamingStyle::Idiomatic),
            "--preserve-names" => naming_override = Some(NamingStyle::Preserve),
            "--strict-safe" => strict_override = Some(true),
            "--config" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("Missing path after --config");
                    return 1;
                }
                config_path = Some(PathBuf::from(&args[i]));
            }
            "--inputs" => {
                i += 1;
                inputs_file = args.get(i).map(PathBuf::from);
            }
            "--fuzz-bounds" => fuzz_bounds = true,
            "--sanitizers" => sanitizers = true,
            "--verify" => verify = true,
            "--stats" => stats = true,
            "-" => input = Some(PathBuf::from("-")),
            flag if flag.starts_with('-') => {
                eprintln!("Unknown flag '{}'", flag);
                return 1;
            }
            path => input = Some(PathBuf::from(path)),
        }
        i += 1;
    }

    let input_path = match input {
        Some(p) => p,
        None => {
            eprintln!("Missing <input> file");
            return 1;
        }
    };

    let is_stdin = input_path.as_os_str() == "-";
    let cfg_hint = if is_stdin { None } else { Some(input_path.as_path()) };
    let cfg = match resolve_effective_config(config_path.as_deref(), cfg_hint) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Config error: {}", e);
            return 1;
        }
    };
    let mut opts = TranspileOptions::from(&cfg);
    if let Some(s) = cpp_std_override {
        opts.cpp_std = s;
    }
    if let Some(n) = naming_override {
        opts.naming_style = n;
    }
    if let Some(st) = strict_override {
        opts.strict_safe_rust = st;
    }

    let from_lang = match from
        .or_else(|| if is_stdin { to.map(|t| t.opposite()) } else { infer_lang(&input_path) })
    {
        Some(l) => l,
        None => {
            eprintln!("Cannot infer source language from {:?}; pass --from cpp|rust", input_path);
            return 1;
        }
    };
    let to_lang = to.unwrap_or_else(|| from_lang.opposite());

    let source = if is_stdin {
        let mut buf = String::new();
        if let Err(e) = std::io::Read::read_to_string(&mut std::io::stdin(), &mut buf) {
            eprintln!("Failed to read stdin: {}", e);
            return 1;
        }
        buf
    } else {
        match fs::read_to_string(&input_path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Failed to read {:?}: {}", input_path, e);
                return 1;
            }
        }
    };

    let res = match transpile_with_config(&source, from_lang, to_lang, &opts) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Transpilation error: {}", e);
            return 1;
        }
    };

    let has_out_file = output.is_some();
    if let Some(out_path) = output {
        if let Some(parent) = out_path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        if let Err(e) = fs::write(&out_path, &res.code) {
            eprintln!("Failed to write {:?}: {}", out_path, e);
            return 1;
        }
        eprintln!(
            "Transpiled {:?} ({}) -> {:?} ({}) in {} us",
            input_path,
            from_lang.display_name(),
            out_path,
            to_lang.display_name(),
            res.stats.total_us
        );
    } else {
        print!("{}", res.code);
    }

    if stats {
        eprintln!(
            "[stats] parse={}us passes={}us codegen={}us total={}us items={}",
            res.stats.parse_us,
            res.stats.pass_us,
            res.stats.codegen_us,
            res.stats.total_us,
            res.stats.ir_items
        );
    }

    if verify {
        let input_cases = match inputs_file {
            Some(ref p) => match load_input_cases(p) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("{}", e);
                    return 1;
                }
            },
            None => Vec::new(),
        };
        let vopts = verifier::VerifyOptions {
            cpp_std: Some(opts.cpp_std.clone()),
            inputs: input_cases,
            fuzz_bounds,
            sanitizers,
        };
        let rep = verifier::verify_equivalence_with_options(
            &source,
            from_lang,
            &res.code,
            to_lang,
            &vopts,
        );
        print_verify_details(&rep);
        if rep.success {
            if has_out_file {
                println!(
                    "[verify] PASS (orig={}ms, {}={}ms)",
                    rep.orig_compile_ms,
                    to_lang.display_name(),
                    rep.target_compile_ms
                );
            } else {
                eprintln!(
                    "[verify] PASS (orig={}ms, {}={}ms)",
                    rep.orig_compile_ms,
                    to_lang.display_name(),
                    rep.target_compile_ms
                );
            }
        } else {
            eprintln!("[verify] FAIL:\n{}", rep.error.unwrap_or_default());
            return 1;
        }
    }
    0
}

fn cmd_verify(args: &[String]) -> i32 {
    let mut input: Option<PathBuf> = None;
    let mut from: Option<Language> = None;
    let mut to: Option<Language> = None;
    let mut cpp_std_override: Option<String> = None;
    let mut naming_override: Option<NamingStyle> = None;
    let mut config_path: Option<PathBuf> = None;
    let mut inputs_file: Option<PathBuf> = None;
    let mut fuzz_bounds = false;
    let mut sanitizers = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--from" => {
                i += 1;
                from = args.get(i).and_then(|s| Language::from_str_name(s));
            }
            "--to" => {
                i += 1;
                to = args.get(i).and_then(|s| Language::from_str_name(s));
            }
            "--cpp-std" => {
                i += 1;
                cpp_std_override = args.get(i).cloned();
            }
            "--idiomatic-names" => naming_override = Some(NamingStyle::Idiomatic),
            "--preserve-names" => naming_override = Some(NamingStyle::Preserve),
            "--config" => {
                i += 1;
                config_path = args.get(i).map(PathBuf::from);
            }
            "--inputs" => {
                i += 1;
                inputs_file = args.get(i).map(PathBuf::from);
            }
            "--fuzz-bounds" => fuzz_bounds = true,
            "--sanitizers" => sanitizers = true,
            p if !p.starts_with('-') => input = Some(PathBuf::from(p)),
            _ => {}
        }
        i += 1;
    }

    let input_path = match input {
        Some(p) => p,
        None => {
            eprintln!("Missing <input> file");
            return 1;
        }
    };
    let cfg = match resolve_effective_config(config_path.as_deref(), Some(&input_path)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Config error: {}", e);
            return 1;
        }
    };
    let mut opts = TranspileOptions::from(&cfg);
    if let Some(s) = cpp_std_override {
        opts.cpp_std = s;
    }
    if let Some(n) = naming_override {
        opts.naming_style = n;
    }

    let from_lang = match from.or_else(|| infer_lang(&input_path)) {
        Some(l) => l,
        None => {
            eprintln!("Cannot infer source language from {:?}", input_path);
            return 1;
        }
    };
    let to_lang = to.unwrap_or_else(|| from_lang.opposite());

    let source = match fs::read_to_string(&input_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to read {:?}: {}", input_path, e);
            return 1;
        }
    };
    let res = match transpile_with_config(&source, from_lang, to_lang, &opts) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Transpilation error: {}", e);
            return 1;
        }
    };
    let input_cases = match inputs_file {
        Some(ref p) => match load_input_cases(p) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("{}", e);
                return 1;
            }
        },
        None => Vec::new(),
    };
    let vopts = verifier::VerifyOptions {
        cpp_std: Some(opts.cpp_std.clone()),
        inputs: input_cases,
        fuzz_bounds,
        sanitizers,
    };
    let rep = verifier::verify_equivalence_with_options(
        &source,
        from_lang,
        &res.code,
        to_lang,
        &vopts,
    );
    print_verify_details(&rep);
    if rep.success {
        println!(
            "PASS {:?} ({} -> {}): transpile={}us, compile={}ms/{}ms",
            input_path,
            from_lang.display_name(),
            to_lang.display_name(),
            res.stats.total_us,
            rep.orig_compile_ms,
            rep.target_compile_ms
        );
        0
    } else {
        eprintln!("FAIL {:?}:\n{}", input_path, rep.error.unwrap_or_default());
        1
    }
}

fn cmd_batch(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("Usage: oxide-bridge batch <input_dir> <output_dir> [--to cpp|rust] [--cpp-std c++17|c++20|c++23] [--idiomatic-names] [--config <path>] [--verify]");
        return 1;
    }
    let in_dir = PathBuf::from(&args[0]);
    let out_dir = PathBuf::from(&args[1]);
    let mut to_override: Option<Language> = None;
    let mut cpp_std_override: Option<String> = None;
    let mut naming_override: Option<NamingStyle> = None;
    let mut config_path: Option<PathBuf> = None;
    let mut verify = false;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--to" => {
                i += 1;
                to_override = args.get(i).and_then(|s| Language::from_str_name(s));
            }
            "--cpp-std" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    cpp_std_override = Some(s.clone());
                }
            }
            "--idiomatic-names" => naming_override = Some(NamingStyle::Idiomatic),
            "--preserve-names" => naming_override = Some(NamingStyle::Preserve),
            "--config" => {
                i += 1;
                config_path = args.get(i).map(PathBuf::from);
            }
            "--verify" => verify = true,
            flag => {
                eprintln!("Unknown flag '{}'", flag);
                return 1;
            }
        }
        i += 1;
    }

    let cfg = match resolve_effective_config(config_path.as_deref(), Some(&in_dir)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Config error: {}", e);
            return 1;
        }
    };
    let mut opts = TranspileOptions::from(&cfg);
    if let Some(s) = cpp_std_override {
        opts.cpp_std = s;
    }
    if let Some(n) = naming_override {
        opts.naming_style = n;
    }
    let cpp_std = opts.cpp_std.clone();

    if let Err(e) = fs::create_dir_all(&out_dir) {
        eprintln!("Failed to create output dir {:?}: {}", out_dir, e);
        return 1;
    }

    if to_override != Some(Language::Cpp) && oxide_bridge::project::is_multifile_cpp_dir(&in_dir) {
        let mut cpp_files = Vec::new();
        oxide_bridge::project::collect_project_dir_files_with_ignores(&in_dir, &in_dir, &cfg.ignore_dirs, &mut cpp_files);
        let project_name = in_dir
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("oxide_project");
        let res = match oxide_bridge::project::transpile_cpp_project_with_options(project_name, &cpp_files, &opts) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("FAIL project {:?}: {}", in_dir, e);
                return 1;
            }
        };
        for f in &res.files {
            let dest = out_dir.join(f.path.trim_start_matches('/'));
            if let Some(parent) = dest.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Err(e) = fs::write(&dest, &f.content) {
                eprintln!("FAIL writing {:?}: {}", dest, e);
                return 1;
            }
        }
        if verify {
            let rep = verifier::verify_cpp_project_equivalence_with_std(
                &cpp_files,
                &res.files,
                Some(&cpp_std),
            );
            if rep.success {
                println!(
                    "PASS project {:?} -> {:?} ({} files, {}us, compile {}ms/{}ms)",
                    project_name,
                    out_dir,
                    res.files.len(),
                    res.total_us,
                    rep.orig_compile_ms,
                    rep.target_compile_ms
                );
                return 0;
            } else {
                eprintln!("FAIL project {:?}:\n{}", project_name, rep.error.unwrap_or_default());
                return 1;
            }
        } else {
            println!(
                "OK   project {:?} -> {:?} ({} files, {}us)",
                project_name,
                out_dir,
                res.files.len(),
                res.total_us
            );
            return 0;
        }
    }

    if to_override != Some(Language::Rust) && oxide_bridge::project::is_multifile_rust_dir(&in_dir) {
        let mut rs_files = Vec::new();
        oxide_bridge::project::collect_rust_project_dir_files_with_ignores(&in_dir, &in_dir, &cfg.ignore_dirs, &mut rs_files);
        let project_name = in_dir
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("oxide_project");
        let res = match oxide_bridge::project::transpile_rust_project_with_options(
            project_name,
            &rs_files,
            &opts,
        ) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("FAIL project {:?}: {}", in_dir, e);
                return 1;
            }
        };
        for f in &res.files {
            let dest = out_dir.join(f.path.trim_start_matches('/'));
            if let Some(parent) = dest.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Err(e) = fs::write(&dest, &f.content) {
                eprintln!("FAIL writing {:?}: {}", dest, e);
                return 1;
            }
        }
        if verify {
            let rep = verifier::verify_rust_project_equivalence(
                &rs_files,
                &res.files,
                Some(&cpp_std),
            );
            if rep.success {
                println!(
                    "PASS project {:?} -> {:?} ({} files, {}us, compile {}ms/{}ms)",
                    project_name,
                    out_dir,
                    res.files.len(),
                    res.total_us,
                    rep.orig_compile_ms,
                    rep.target_compile_ms
                );
                return 0;
            } else {
                eprintln!("FAIL project {:?}:\n{}", project_name, rep.error.unwrap_or_default());
                return 1;
            }
        } else {
            println!(
                "OK   project {:?} -> {:?} ({} files, {}us)",
                project_name,
                out_dir,
                res.files.len(),
                res.total_us
            );
            return 0;
        }
    }

    let mut entries: Vec<PathBuf> = match fs::read_dir(&in_dir) {
        Ok(rd) => rd.filter_map(|e| e.ok().map(|x| x.path())).collect(),
        Err(e) => {
            eprintln!("Failed to read dir {:?}: {}", in_dir, e);
            return 1;
        }
    };
    entries.sort();

    let mut total = 0usize;
    let mut passed = 0usize;

    for path in entries {
        if !path.is_file() {
            continue;
        }
        let Some(from_lang) = infer_lang(&path) else {
            continue;
        };
        let to_lang = to_override.unwrap_or_else(|| from_lang.opposite());
        total += 1;

        let source = match fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("FAIL {:?}: {}", path, e);
                continue;
            }
        };
        let res = match transpile_with_config(&source, from_lang, to_lang, &opts) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("FAIL {:?}: {}", path, e);
                continue;
            }
        };

        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("out");
        let out_path = out_dir.join(format!("{}.{}", stem, to_lang.default_extension()));
        if let Err(e) = fs::write(&out_path, &res.code) {
            eprintln!("FAIL writing {:?}: {}", out_path, e);
            continue;
        }

        if verify {
            let rep = verifier::verify_equivalence(&source, from_lang, &res.code, to_lang);
            if rep.success {
                passed += 1;
                println!(
                    "PASS {:?} -> {:?} ({}us, compile {}ms/{}ms)",
                    path.file_name().unwrap_or_default(),
                    out_path.file_name().unwrap_or_default(),
                    res.stats.total_us,
                    rep.orig_compile_ms,
                    rep.target_compile_ms
                );
            } else {
                eprintln!(
                    "FAIL {:?}:\n{}",
                    path.file_name().unwrap_or_default(),
                    rep.error.unwrap_or_default()
                );
            }
        } else {
            passed += 1;
            println!(
                "OK   {:?} -> {:?} ({}us)",
                path.file_name().unwrap_or_default(),
                out_path.file_name().unwrap_or_default(),
                res.stats.total_us
            );
        }
    }

    println!("Batch complete: {}/{} succeeded.", passed, total);
    if passed == total && total > 0 { 0 } else { 1 }
}

fn snapshot_watch_mtimes(path: &Path, out: &mut HashMap<PathBuf, (SystemTime, u64)>) {
    if path.is_file() {
        if let Ok(meta) = fs::metadata(path) {
            let mtime = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            out.insert(path.to_path_buf(), (mtime, meta.len()));
        }
        return;
    }
    let Ok(rd) = fs::read_dir(path) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if !matches!(name, "target" | ".git" | "node_modules") {
                snapshot_watch_mtimes(&p, out);
            }
        } else if p.is_file() {
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if matches!(ext.as_str(), "cpp" | "cc" | "cxx" | "h" | "hpp" | "hh" | "hxx" | "c" | "rs") {
                if let Ok(meta) = fs::metadata(&p) {
                    let mtime = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                    out.insert(p, (mtime, meta.len()));
                }
            }
        }
    }
}

fn run_watch_once(
    input: &Path,
    output: &Path,
    to_override: Option<Language>,
    cpp_std: &str,
    verify: bool,
) -> i32 {
    if input.is_file() {
        let Some(from_lang) = infer_lang(input) else {
            eprintln!("[watch] Cannot infer language for {:?}", input);
            return 1;
        };
        let to_lang = to_override.unwrap_or_else(|| from_lang.opposite());
        let src = match fs::read_to_string(input) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("[watch] Read error {:?}: {}", input, e);
                return 1;
            }
        };
        let res = match oxide_bridge::transpile_with_options(&src, from_lang, to_lang, cpp_std, true) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("[watch] Transpile error: {}", e);
                return 1;
            }
        };
        let out_file = if output.is_dir() {
            let stem = input.file_stem().and_then(|s| s.to_str()).unwrap_or("out");
            output.join(format!("{}.{}", stem, to_lang.default_extension()))
        } else {
            output.to_path_buf()
        };
        if let Some(parent) = out_file.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        if let Err(e) = fs::write(&out_file, &res.code) {
            eprintln!("[watch] Write error {:?}: {}", out_file, e);
            return 1;
        }
        if verify {
            let rep = verifier::verify_equivalence_with_std(&src, from_lang, &res.code, to_lang, Some(cpp_std));
            if rep.success {
                println!(
                    "[watch] PASS {:?} -> {:?} ({}us, run {}us/{}us)",
                    input.file_name().unwrap_or_default(),
                    out_file.file_name().unwrap_or_default(),
                    res.stats.total_us,
                    rep.orig_run_us,
                    rep.target_run_us
                );
                return 0;
            } else {
                eprintln!("[watch] FAIL verify:\n{}", rep.error.unwrap_or_default());
                return 1;
            }
        }
        println!(
            "[watch] OK {:?} -> {:?} ({}us)",
            input.file_name().unwrap_or_default(),
            out_file.file_name().unwrap_or_default(),
            res.stats.total_us
        );
        return 0;
    }

    let mut batch_args = vec![
        input.to_string_lossy().into_owned(),
        output.to_string_lossy().into_owned(),
        "--cpp-std".to_string(),
        cpp_std.to_string(),
    ];
    if let Some(t) = to_override {
        batch_args.push("--to".to_string());
        batch_args.push(match t {
            Language::Cpp => "cpp".to_string(),
            Language::Rust => "rust".to_string(),
        });
    }
    if verify {
        batch_args.push("--verify".to_string());
    }
    cmd_batch(&batch_args)
}

fn cmd_watch(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!(
            "Usage: oxide-bridge watch <input> <output> [--to cpp|rust] [--cpp-std c++17|c++20|c++23] [--verify] [--interval <ms>] [--max-cycles <N>]"
        );
        return 1;
    }
    let input = PathBuf::from(&args[0]);
    let output = PathBuf::from(&args[1]);
    let mut to_override: Option<Language> = None;
    let mut cpp_std = String::from("c++20");
    let mut verify = false;
    let mut interval_ms: u64 = 500;
    let mut max_cycles: Option<usize> = None;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--to" => {
                i += 1;
                to_override = args.get(i).and_then(|s| Language::from_str_name(s));
            }
            "--cpp-std" => {
                i += 1;
                if let Some(s) = args.get(i) {
                    cpp_std = s.clone();
                }
            }
            "--verify" => verify = true,
            "--interval" => {
                i += 1;
                if let Some(ms) = args.get(i).and_then(|s| s.parse::<u64>().ok()) {
                    interval_ms = ms.max(50);
                }
            }
            "--max-cycles" => {
                i += 1;
                if let Some(n) = args.get(i).and_then(|s| s.parse::<usize>().ok()) {
                    max_cycles = Some(n);
                }
            }
            flag => {
                eprintln!("Unknown flag '{}'", flag);
                return 1;
            }
        }
        i += 1;
    }

    if !input.exists() {
        eprintln!("Watch input path does not exist: {:?}", input);
        return 1;
    }

    println!("[watch] Watching {:?} -> {:?} (poll {}ms)", input, output, interval_ms);
    let mut prev = HashMap::new();
    snapshot_watch_mtimes(&input, &mut prev);
    let mut last_code = run_watch_once(&input, &output, to_override, &cpp_std, verify);
    let mut cycles = 1usize;

    loop {
        if let Some(limit) = max_cycles {
            if cycles >= limit {
                return last_code;
            }
        }
        std::thread::sleep(Duration::from_millis(interval_ms));
        let mut curr = HashMap::new();
        snapshot_watch_mtimes(&input, &mut curr);
        if curr != prev {
            prev = curr;
            cycles += 1;
            println!("[watch] Change detected, rebuilding...");
            last_code = run_watch_once(&input, &output, to_override, &cpp_std, verify);
        } else if max_cycles.is_some() {
            cycles += 1;
        }
    }
}

fn cmd_ffi(args: &[String]) -> i32 {
    let mut input: Option<String> = None;
    let mut output: Option<PathBuf> = None;
    let mut to: Option<String> = None;
    let mut lib_name: Option<String> = None;
    let mut guard: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("Missing path after -o");
                    return 1;
                }
                output = Some(PathBuf::from(&args[i]));
            }
            "--to" => {
                i += 1;
                to = args.get(i).cloned();
            }
            "--lib" => {
                i += 1;
                lib_name = args.get(i).cloned();
            }
            "--guard" => {
                i += 1;
                guard = args.get(i).cloned();
            }
            "-" => input = Some("-".to_string()),
            flag if flag.starts_with('-') => {
                eprintln!("Unknown flag '{}'", flag);
                return 1;
            }
            path => input = Some(path.to_string()),
        }
        i += 1;
    }

    let Some(in_str) = input else {
        eprintln!("Usage: oxide-bridge ffi <input> [-o <output>] [--to rust|c|h] [--lib <name>] [--guard <GUARD>]");
        return 1;
    };

    let source = if in_str == "-" {
        let mut buf = String::new();
        if let Err(e) = std::io::Read::read_to_string(&mut std::io::stdin(), &mut buf) {
            eprintln!("Failed to read stdin: {}", e);
            return 1;
        }
        buf
    } else {
        match fs::read_to_string(&in_str) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Failed to read {}: {}", in_str, e);
                return 1;
            }
        }
    };

    let target = to
        .as_deref()
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| {
            if in_str.ends_with(".rs") {
                "h".to_string()
            } else {
                "rust".to_string()
            }
        });

    let generated = match target.as_str() {
        "rust" | "rs" => ffi::generate_rust_ffi_from_cpp_header(&source, lib_name.as_deref()),
        "c" | "h" | "hpp" | "cpp" => ffi::generate_c_header_from_rust(&source, guard.as_deref()),
        other => {
            eprintln!("Invalid --to '{}' for ffi (use rust|c|h)", other);
            return 1;
        }
    };

    let code = match generated {
        Ok(c) => c,
        Err(e) => {
            eprintln!("FFI generation error: {}", e);
            return 1;
        }
    };

    if let Some(out_path) = output {
        if let Some(parent) = out_path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        if let Err(e) = fs::write(&out_path, &code) {
            eprintln!("Failed to write {:?}: {}", out_path, e);
            return 1;
        }
        eprintln!("Generated FFI bindings -> {:?}", out_path);
    } else {
        print!("{}", code);
    }
    0
}

fn cmd_dump_ir(args: &[String]) -> i32 {
    let mut input: Option<PathBuf> = None;
    let mut from: Option<Language> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--from" => {
                i += 1;
                from = args.get(i).and_then(|s| Language::from_str_name(s));
            }
            "-" => input = Some(PathBuf::from("-")),
            p if !p.starts_with('-') => input = Some(PathBuf::from(p)),
            _ => {}
        }
        i += 1;
    }

    let input_path = match input {
        Some(p) => p,
        None => {
            eprintln!("Missing <input> file");
            return 1;
        }
    };
    let is_stdin = input_path.as_os_str() == "-";
    let from_lang = match from.or_else(|| if is_stdin { Some(Language::Cpp) } else { infer_lang(&input_path) }) {
        Some(l) => l,
        None => {
            eprintln!("Cannot infer source language from {:?}", input_path);
            return 1;
        }
    };
    let source = if is_stdin {
        let mut buf = String::new();
        if let Err(e) = std::io::Read::read_to_string(&mut std::io::stdin(), &mut buf) {
            eprintln!("Failed to read stdin: {}", e);
            return 1;
        }
        buf
    } else {
        match fs::read_to_string(&input_path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Failed to read {:?}: {}", input_path, e);
                return 1;
            }
        }
    };
    match dump_ir(&source, from_lang) {
        Ok(ir_text) => {
            print!("{}", ir_text);
            0
        }
        Err(e) => {
            eprintln!("IR error: {}", e);
            1
        }
    }
}

fn cmd_ui(args: &[String]) -> i32 {
    let mut host = String::from("127.0.0.1");
    let mut port: u16 = 8787;
    let mut open_browser = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--host" => {
                i += 1;
                if let Some(h) = args.get(i) {
                    host = h.clone();
                } else {
                    eprintln!("Missing value after --host");
                    return 1;
                }
            }
            "--port" | "-p" => {
                i += 1;
                if let Some(p) = args.get(i).and_then(|s| s.parse::<u16>().ok()) {
                    port = p;
                } else {
                    eprintln!("Invalid port after --port");
                    return 1;
                }
            }
            "--open" => open_browser = true,
            flag => {
                eprintln!("Unknown flag '{}'", flag);
                return 1;
            }
        }
        i += 1;
    }

    if let Err(e) = server::run_server(&host, port, open_browser) {
        eprintln!("UI server error: {}", e);
        return 1;
    }
    0
}

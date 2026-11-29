use oxide_bridge::diagnostics::Language;
use oxide_bridge::{dump_ir, server, transpile, verifier};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    println!(
        "OxideBridge v{} - Fast bidirectional C++ <-> Rust transpiler\n\n\
        USAGE:\n\
          oxide-bridge ui [--port <PORT>] [--host <HOST>] [--open]\n\
          oxide-bridge transpile <input> [-o <output>] [--from cpp|rust] [--to rust|cpp] [--verify] [--stats]\n\
          oxide-bridge verify <input> [--from cpp|rust] [--to rust|cpp]\n\
          oxide-bridge batch <input_dir> <output_dir> [--to cpp|rust] [--verify]\n\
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

fn cmd_transpile(args: &[String]) -> i32 {
    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut from: Option<Language> = None;
    let mut to: Option<Language> = None;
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
            "--verify" => verify = true,
            "--stats" => stats = true,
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

    let from_lang = match from.or_else(|| infer_lang(&input_path)) {
        Some(l) => l,
        None => {
            eprintln!("Cannot infer source language from {:?}; pass --from cpp|rust", input_path);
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

    let res = match transpile(&source, from_lang, to_lang) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Transpilation error: {}", e);
            return 1;
        }
    };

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
        println!(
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
        let rep = verifier::verify_equivalence(&source, from_lang, &res.code, to_lang);
        if rep.success {
            println!(
                "[verify] PASS (orig={}ms, {}={}ms)",
                rep.orig_compile_ms,
                to_lang.display_name(),
                rep.target_compile_ms
            );
        } else {
            eprintln!("[verify] FAIL:\n{}", rep.error.unwrap_or_default());
            return 1;
        }
    }
    0
}

fn cmd_verify(args: &[String]) -> i32 {
    let mut new_args = args.to_vec();
    new_args.push("--verify".to_string());
    // Write to a temporary discard path or just verify via transpile
    let mut input: Option<PathBuf> = None;
    let mut from: Option<Language> = None;
    let mut to: Option<Language> = None;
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
    let res = match transpile(&source, from_lang, to_lang) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Transpilation error: {}", e);
            return 1;
        }
    };
    let rep = verifier::verify_equivalence(&source, from_lang, &res.code, to_lang);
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
        eprintln!("Usage: oxide-bridge batch <input_dir> <output_dir> [--to cpp|rust] [--verify]");
        return 1;
    }
    let in_dir = PathBuf::from(&args[0]);
    let out_dir = PathBuf::from(&args[1]);
    let mut to_override: Option<Language> = None;
    let mut verify = false;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--to" => {
                i += 1;
                to_override = args.get(i).and_then(|s| Language::from_str_name(s));
            }
            "--verify" => verify = true,
            flag => {
                eprintln!("Unknown flag '{}'", flag);
                return 1;
            }
        }
        i += 1;
    }

    if let Err(e) = fs::create_dir_all(&out_dir) {
        eprintln!("Failed to create output dir {:?}: {}", out_dir, e);
        return 1;
    }

    if to_override != Some(Language::Cpp) && oxide_bridge::project::is_multifile_cpp_dir(&in_dir) {
        let mut cpp_files = Vec::new();
        oxide_bridge::project::collect_project_dir_files(&in_dir, &in_dir, &mut cpp_files);
        let project_name = in_dir
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("oxide_project");
        let res = match oxide_bridge::project::transpile_cpp_project(project_name, &cpp_files) {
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
            let rep = verifier::verify_cpp_project_equivalence(&cpp_files, &res.files);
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
        let res = match transpile(&source, from_lang, to_lang) {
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
    let from_lang = match from.or_else(|| infer_lang(&input_path)) {
        Some(l) => l,
        None => {
            eprintln!("Cannot infer source language from {:?}", input_path);
            return 1;
        }
    };
    let source = match fs::read_to_string(&input_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to read {:?}: {}", input_path, e);
            return 1;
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

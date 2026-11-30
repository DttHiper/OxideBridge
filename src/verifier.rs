use crate::diagnostics::Language;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

static VERIFY_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct InputCaseResult {
    pub label: String,
    pub input: String,
    pub orig_stdout: String,
    pub target_stdout: String,
    pub orig_exit: i32,
    pub target_exit: i32,
    pub passed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SanitizerReport {
    pub cpp_sanitizer_ran: bool,
    pub cpp_sanitizer_passed: bool,
    pub cpp_sanitizer_message: String,
    pub miri_available: bool,
    pub miri_ran: bool,
    pub miri_passed: bool,
    pub miri_message: String,
}

#[derive(Debug, Clone, Default)]
pub struct VerifyOptions {
    pub cpp_std: Option<String>,
    pub inputs: Vec<(String, String)>,
    pub fuzz_bounds: bool,
    pub sanitizers: bool,
    pub cpp_defines: BTreeMap<String, Option<String>>,
    pub cpp_include_dirs: Vec<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct VerifyReport {
    pub success: bool,
    pub orig_stdout: String,
    pub target_stdout: String,
    pub orig_compile_ms: u128,
    pub target_compile_ms: u128,
    pub orig_run_us: u128,
    pub target_run_us: u128,
    pub orig_bin_bytes: u64,
    pub target_bin_bytes: u64,
    pub error: Option<String>,
    pub case_results: Vec<InputCaseResult>,
    pub sanitizer_report: Option<SanitizerReport>,
}

/// Normalizes a C++ standard option to `-std=c++17`, `-std=c++20`, or `-std=c++23`.
pub fn normalize_cpp_std(raw: Option<&str>) -> &'static str {
    match raw.unwrap_or("c++20").to_ascii_lowercase().as_str() {
        "c++17" | "17" => "-std=c++17",
        "c++23" | "23" => "-std=c++23",
        _ => "-std=c++20",
    }
}

/// Compiles and executes both original and transpiled code, verifying identical stdout.
pub fn verify_equivalence(
    orig_code: &str,
    from: Language,
    target_code: &str,
    to: Language,
) -> VerifyReport {
    verify_equivalence_with_std(orig_code, from, target_code, to, None)
}

/// Compiles and executes both original and transpiled code using an explicit C++ standard.
pub fn verify_equivalence_with_std(
    orig_code: &str,
    from: Language,
    target_code: &str,
    to: Language,
    cpp_std: Option<&str>,
) -> VerifyReport {
    let opts = VerifyOptions {
        cpp_std: cpp_std.map(str::to_string),
        ..VerifyOptions::default()
    };
    verify_equivalence_with_options(orig_code, from, target_code, to, &opts)
}

/// Compiles and executes both original and transpiled code with multi-input,
/// boundary-value fuzzing (`--fuzz-bounds`), and sanitizer/Miri options (`--sanitizers`).
pub fn verify_equivalence_with_options(
    orig_code: &str,
    from: Language,
    target_code: &str,
    to: Language,
    opts: &VerifyOptions,
) -> VerifyReport {
    let std_flag = normalize_cpp_std(opts.cpp_std.as_deref());
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = VERIFY_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_dir = std::env::temp_dir().join(format!(
        "oxide_bridge_verify_{}_{}_{}",
        std::process::id(),
        nanos,
        seq
    ));

    if let Err(e) = fs::create_dir_all(&tmp_dir) {
        return fail_report(format!("Failed to create temp dir: {}", e));
    }

    let bin_ext = if cfg!(windows) { ".exe" } else { "" };
    let orig_src = tmp_dir.join(format!("orig.{}", from.default_extension()));
    let target_src = tmp_dir.join(format!("target.{}", to.default_extension()));
    let orig_bin = tmp_dir.join(format!("orig_bin{}", bin_ext));
    let target_bin = tmp_dir.join(format!("target_bin{}", bin_ext));

    if let Err(e) = fs::write(&orig_src, orig_code) {
        let _ = fs::remove_dir_all(&tmp_dir);
        return fail_report(format!("Failed to write original source: {}", e));
    }
    if let Err(e) = fs::write(&target_src, target_code) {
        let _ = fs::remove_dir_all(&tmp_dir);
        return fail_report(format!("Failed to write target source: {}", e));
    }

    let (orig_compile_ms, orig_err) =
        compile_file_with_ctx(&orig_src, &orig_bin, from, std_flag, &opts.cpp_defines, &opts.cpp_include_dirs);
    if let Some(err) = orig_err {
        let _ = fs::remove_dir_all(&tmp_dir);
        return fail_report(format!(
            "Original {} compile failed:\n{}",
            from.display_name(),
            err
        ));
    }

    let (target_compile_ms, target_err) =
        compile_file_with_ctx(&target_src, &target_bin, to, std_flag, &opts.cpp_defines, &opts.cpp_include_dirs);
    if let Some(err) = target_err {
        let _ = fs::remove_dir_all(&tmp_dir);
        return fail_report(format!(
            "Transpiled {} compile failed:\n{}",
            to.display_name(),
            err
        ));
    }

    let orig_bin_bytes = fs::metadata(&orig_bin).map(|m| m.len()).unwrap_or(0);
    let target_bin_bytes = fs::metadata(&target_bin).map(|m| m.len()).unwrap_or(0);

    let mut cases = opts.inputs.clone();
    if opts.fuzz_bounds {
        cases.push(("bound:0".to_string(), "0\n".to_string()));
        cases.push(("bound:-1".to_string(), "-1\n".to_string()));
        cases.push(("bound:1".to_string(), "1\n".to_string()));
        cases.push(("bound:INT_MAX".to_string(), "2147483647\n".to_string()));
        cases.push(("bound:INT_MIN".to_string(), "-2147483648\n".to_string()));
        cases.push(("bound:empty".to_string(), String::new()));
    }

    let mut case_results = Vec::new();
    let (orig_out, target_out, orig_run_us, target_run_us, mut success, mut error) = if cases.is_empty() {
        let (orig_out, orig_run_us) = match run_binary_timed(&orig_bin) {
            Ok(o) => o,
            Err(e) => {
                let _ = fs::remove_dir_all(&tmp_dir);
                return fail_report(format!("Original execution failed: {}", e));
            }
        };
        let (target_out, target_run_us) = match run_binary_timed(&target_bin) {
            Ok(o) => o,
            Err(e) => {
                let _ = fs::remove_dir_all(&tmp_dir);
                return fail_report(format!("Transpiled execution failed: {}", e));
            }
        };
        let orig_norm = orig_out.replace("\r\n", "\n");
        let target_norm = target_out.replace("\r\n", "\n");
        let ok = orig_norm == target_norm;
        let err = if ok {
            None
        } else {
            Some(format!(
                "Stdout mismatch!\n--- Original ({}) ---\n{}\n--- Transpiled ({}) ---\n{}",
                from.display_name(),
                orig_out,
                to.display_name(),
                target_out
            ))
        };
        (orig_out, target_out, orig_run_us, target_run_us, ok, err)
    } else {
        let mut all_ok = true;
        let mut total_orig_us = 0u128;
        let mut total_tgt_us = 0u128;
        let mut mismatches = Vec::new();
        for (label, input_data) in &cases {
            let (o_out, o_code, o_us) = match run_binary_with_stdin(&orig_bin, input_data) {
                Ok(r) => r,
                Err(e) => {
                    let _ = fs::remove_dir_all(&tmp_dir);
                    return fail_report(format!("Original execution failed ({}): {}", label, e));
                }
            };
            let (t_out, t_code, t_us) = match run_binary_with_stdin(&target_bin, input_data) {
                Ok(r) => r,
                Err(e) => {
                    let _ = fs::remove_dir_all(&tmp_dir);
                    return fail_report(format!("Transpiled execution failed ({}): {}", label, e));
                }
            };
            total_orig_us += o_us;
            total_tgt_us += t_us;
            let o_norm = o_out.replace("\r\n", "\n");
            let t_norm = t_out.replace("\r\n", "\n");
            let passed = o_norm == t_norm && o_code == t_code;
            if !passed {
                all_ok = false;
                mismatches.push(format!(
                    "[{}] exit {}/{} | orig={:?} | target={:?}",
                    label, o_code, t_code, o_norm.trim(), t_norm.trim()
                ));
            }
            case_results.push(InputCaseResult {
                label: label.clone(),
                input: input_data.clone(),
                orig_stdout: o_out,
                target_stdout: t_out,
                orig_exit: o_code,
                target_exit: t_code,
                passed,
            });
        }
        let first_orig = case_results.first().map(|c| c.orig_stdout.clone()).unwrap_or_default();
        let first_tgt = case_results.first().map(|c| c.target_stdout.clone()).unwrap_or_default();
        let err = if all_ok {
            None
        } else {
            Some(format!("Input case mismatches:\n{}", mismatches.join("\n")))
        };
        (
            first_orig,
            first_tgt,
            total_orig_us / cases.len() as u128,
            total_tgt_us / cases.len() as u128,
            all_ok,
            err,
        )
    };

    let sanitizer_report = if opts.sanitizers {
        let cpp_src_path = if from == Language::Cpp { &orig_src } else { &target_src };
        let rust_src_path = if from == Language::Rust { &orig_src } else { &target_src };
        let rep = run_sanitizers_and_miri(&tmp_dir, cpp_src_path, rust_src_path, std_flag, &cases);
        if rep.cpp_sanitizer_ran && !rep.cpp_sanitizer_passed {
            success = false;
            let msg = format!("C++ Sanitizer failure: {}", rep.cpp_sanitizer_message);
            error = Some(match error {
                Some(e) => format!("{}\n{}", e, msg),
                None => msg,
            });
        }
        if rep.miri_ran && !rep.miri_passed {
            success = false;
            let msg = format!("Rust Miri failure: {}", rep.miri_message);
            error = Some(match error {
                Some(e) => format!("{}\n{}", e, msg),
                None => msg,
            });
        }
        Some(rep)
    } else {
        None
    };

    let _ = fs::remove_dir_all(&tmp_dir);

    VerifyReport {
        success,
        orig_stdout: orig_out,
        target_stdout: target_out,
        orig_compile_ms,
        target_compile_ms,
        orig_run_us,
        target_run_us,
        orig_bin_bytes,
        target_bin_bytes,
        error,
        case_results,
        sanitizer_report,
    }
}

/// Compiles and executes a multi-file C++ project and its transpiled modular Rust crate,
/// verifying identical stdout.
pub fn verify_cpp_project_equivalence(
    cpp_files: &[crate::project::ProjectFile],
    rust_files: &[crate::project::ProjectFile],
) -> VerifyReport {
    verify_cpp_project_equivalence_with_std(cpp_files, rust_files, None)
}

/// Multi-file C++ -> Rust verification with explicit C++ standard.
pub fn verify_cpp_project_equivalence_with_std(
    cpp_files: &[crate::project::ProjectFile],
    rust_files: &[crate::project::ProjectFile],
    cpp_std: Option<&str>,
) -> VerifyReport {
    let std_flag = normalize_cpp_std(cpp_std);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_dir = std::env::temp_dir().join(format!(
        "oxide_bridge_proj_verify_{}_{}",
        std::process::id(),
        nanos
    ));
    let cpp_dir = tmp_dir.join("cpp");
    let rust_dir = tmp_dir.join("rust");

    if let Err(e) = fs::create_dir_all(&cpp_dir).and_then(|_| fs::create_dir_all(&rust_dir)) {
        return fail_report(format!("Failed to create temp dir: {}", e));
    }

    let norm_cpp = crate::project::normalize_project_files(cpp_files);
    let mut cpp_sources: Vec<PathBuf> = Vec::new();
    let mut include_dirs: Vec<PathBuf> = vec![cpp_dir.clone()];
    for f in &norm_cpp {
        let rel = f.path.trim_start_matches('/');
        let dest = cpp_dir.join(rel);
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
            if !include_dirs.iter().any(|d| d == parent) {
                include_dirs.push(parent.to_path_buf());
            }
        }
        if let Err(e) = fs::write(&dest, &f.content) {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Failed to write C++ file {}: {}", f.path, e));
        }
        let lower = rel.to_ascii_lowercase();
        if lower.ends_with(".cpp")
            || lower.ends_with(".cc")
            || lower.ends_with(".cxx")
            || lower.ends_with(".c")
        {
            cpp_sources.push(dest);
        }
    }

    if cpp_sources.is_empty() {
        let _ = fs::remove_dir_all(&tmp_dir);
        return fail_report("No C++ source (.cpp/.cc/.cxx/.c) files to compile".to_string());
    }

    for f in rust_files {
        let rel = f.path.trim_start_matches('/');
        let dest = rust_dir.join(rel);
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Err(e) = fs::write(&dest, &f.content) {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Failed to write Rust file {}: {}", f.path, e));
        }
    }

    let bin_ext = if cfg!(windows) { ".exe" } else { "" };
    let orig_bin = tmp_dir.join(format!("orig_proj_bin{}", bin_ext));
    let target_bin = tmp_dir.join(format!("target_proj_bin{}", bin_ext));

    let t0 = Instant::now();
    let mut cpp_cmd = new_cmd(find_compiler("clang++"));
    cpp_cmd
        .arg(std_flag)
        .arg("-O2")
        .arg("-Wall")
        .arg("-Wextra");
    for inc in &include_dirs {
        cpp_cmd.arg("-I").arg(inc);
    }
    for s in &cpp_sources {
        cpp_cmd.arg(s);
    }
    cpp_cmd.arg("-o").arg(&orig_bin);
    let cpp_out = cpp_cmd.output();
    let orig_compile_ms = t0.elapsed().as_millis();
    match cpp_out {
        Ok(o) if o.status.success() => {}
        Ok(o) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!(
                "Original C++ project compile failed:\n{}",
                String::from_utf8_lossy(&o.stderr)
            ));
        }
        Err(e) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Failed to invoke C++ compiler (clang++/g++): {}", e));
        }
    }

    let t1 = Instant::now();
    let rust_main = rust_dir.join("src").join("main.rs");
    let rust_out = new_cmd(find_compiler("rustc"))
        .arg("--edition")
        .arg("2021")
        .arg("-O")
        .arg(&rust_main)
        .arg("-o")
        .arg(&target_bin)
        .output();
    let target_compile_ms = t1.elapsed().as_millis();
    match rust_out {
        Ok(o) if o.status.success() => {}
        Ok(o) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!(
                "Transpiled Rust crate compile failed:\n{}",
                String::from_utf8_lossy(&o.stderr)
            ));
        }
        Err(e) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Failed to invoke rustc: {}", e));
        }
    }

    let orig_bin_bytes = fs::metadata(&orig_bin).map(|m| m.len()).unwrap_or(0);
    let target_bin_bytes = fs::metadata(&target_bin).map(|m| m.len()).unwrap_or(0);

    let (orig_stdout, orig_run_us) = match run_binary_timed(&orig_bin) {
        Ok(o) => o,
        Err(e) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Original project execution failed: {}", e));
        }
    };
    let (target_stdout, target_run_us) = match run_binary_timed(&target_bin) {
        Ok(o) => o,
        Err(e) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Transpiled project execution failed: {}", e));
        }
    };

    let _ = fs::remove_dir_all(&tmp_dir);
    let orig_norm = orig_stdout.replace("\r\n", "\n");
    let target_norm = target_stdout.replace("\r\n", "\n");
    let success = orig_norm == target_norm;
    let error = if success {
        None
    } else {
        Some(format!(
            "Stdout mismatch!\n--- Original (C++) ---\n{}\n--- Transpiled (Rust) ---\n{}",
            orig_stdout, target_stdout
        ))
    };

    VerifyReport {
        success,
        orig_stdout,
        target_stdout,
        orig_compile_ms,
        target_compile_ms,
        orig_run_us,
        target_run_us,
        orig_bin_bytes,
        target_bin_bytes,
        error,
        case_results: Vec::new(),
        sanitizer_report: None,
    }
}

/// Compiles and executes a multi-file Rust project and its transpiled C++ project,
/// verifying identical stdout and collecting benchmark metrics.
pub fn verify_rust_project_equivalence(
    rust_files: &[crate::project::ProjectFile],
    cpp_files: &[crate::project::ProjectFile],
    cpp_std: Option<&str>,
) -> VerifyReport {
    let std_flag = normalize_cpp_std(cpp_std);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_dir = std::env::temp_dir().join(format!(
        "oxide_bridge_rs_proj_verify_{}_{}",
        std::process::id(),
        nanos
    ));
    let rust_dir = tmp_dir.join("rust");
    let cpp_dir = tmp_dir.join("cpp");

    if let Err(e) = fs::create_dir_all(&rust_dir).and_then(|_| fs::create_dir_all(&cpp_dir)) {
        return fail_report(format!("Failed to create temp dir: {}", e));
    }

    let norm_rust = crate::project::normalize_rust_project_files(rust_files);
    for f in &norm_rust {
        let rel = f.path.trim_start_matches('/');
        let dest = rust_dir.join(rel);
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Err(e) = fs::write(&dest, &f.content) {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Failed to write Rust file {}: {}", f.path, e));
        }
    }

    let mut cpp_sources: Vec<PathBuf> = Vec::new();
    let mut include_dirs: Vec<PathBuf> = vec![cpp_dir.clone()];
    let cpp_include = cpp_dir.join("include");
    include_dirs.push(cpp_include);
    for f in cpp_files {
        let rel = f.path.trim_start_matches('/');
        let dest = cpp_dir.join(rel);
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Err(e) = fs::write(&dest, &f.content) {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Failed to write C++ file {}: {}", f.path, e));
        }
        let lower = rel.to_ascii_lowercase();
        if lower.ends_with(".cpp")
            || lower.ends_with(".cc")
            || lower.ends_with(".cxx")
            || lower.ends_with(".c")
        {
            cpp_sources.push(dest);
        }
    }
    if cpp_sources.is_empty() {
        let _ = fs::remove_dir_all(&tmp_dir);
        return fail_report("No C++ source (.cpp) files to compile".to_string());
    }

    let bin_ext = if cfg!(windows) { ".exe" } else { "" };
    let orig_bin = tmp_dir.join(format!("orig_rs_proj_bin{}", bin_ext));
    let target_bin = tmp_dir.join(format!("target_cpp_proj_bin{}", bin_ext));

    let rust_main = if rust_dir.join("main.rs").is_file() {
        rust_dir.join("main.rs")
    } else if rust_dir.join("src").join("main.rs").is_file() {
        rust_dir.join("src").join("main.rs")
    } else {
        let _ = fs::remove_dir_all(&tmp_dir);
        return fail_report("Rust multi-file project requires main.rs".to_string());
    };

    let t0 = Instant::now();
    let rust_out = new_cmd(find_compiler("rustc"))
        .arg("--edition")
        .arg("2021")
        .arg("-O")
        .arg(&rust_main)
        .arg("-o")
        .arg(&orig_bin)
        .output();
    let orig_compile_ms = t0.elapsed().as_millis();
    match rust_out {
        Ok(o) if o.status.success() => {}
        Ok(o) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!(
                "Original Rust project compile failed:\n{}",
                String::from_utf8_lossy(&o.stderr)
            ));
        }
        Err(e) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Failed to invoke rustc: {}", e));
        }
    }

    let t1 = Instant::now();
    let mut cpp_cmd = new_cmd(find_compiler("clang++"));
    cpp_cmd
        .arg(std_flag)
        .arg("-O2")
        .arg("-Wall")
        .arg("-Wextra");
    for inc in &include_dirs {
        cpp_cmd.arg("-I").arg(inc);
    }
    for s in &cpp_sources {
        cpp_cmd.arg(s);
    }
    cpp_cmd.arg("-o").arg(&target_bin);
    let cpp_out = cpp_cmd.output();
    let target_compile_ms = t1.elapsed().as_millis();
    match cpp_out {
        Ok(o) if o.status.success() => {}
        Ok(o) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!(
                "Transpiled C++ project compile failed:\n{}",
                String::from_utf8_lossy(&o.stderr)
            ));
        }
        Err(e) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Failed to invoke C++ compiler (clang++/g++): {}", e));
        }
    }

    let orig_bin_bytes = fs::metadata(&orig_bin).map(|m| m.len()).unwrap_or(0);
    let target_bin_bytes = fs::metadata(&target_bin).map(|m| m.len()).unwrap_or(0);

    let (orig_stdout, orig_run_us) = match run_binary_timed(&orig_bin) {
        Ok(o) => o,
        Err(e) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Original Rust project execution failed: {}", e));
        }
    };
    let (target_stdout, target_run_us) = match run_binary_timed(&target_bin) {
        Ok(o) => o,
        Err(e) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Transpiled C++ project execution failed: {}", e));
        }
    };

    let _ = fs::remove_dir_all(&tmp_dir);
    let orig_norm = orig_stdout.replace("\r\n", "\n");
    let target_norm = target_stdout.replace("\r\n", "\n");
    let success = orig_norm == target_norm;
    let error = if success {
        None
    } else {
        Some(format!(
            "Stdout mismatch!\n--- Original (Rust) ---\n{}\n--- Transpiled (C++) ---\n{}",
            orig_stdout, target_stdout
        ))
    };

    VerifyReport {
        success,
        orig_stdout,
        target_stdout,
        orig_compile_ms,
        target_compile_ms,
        orig_run_us,
        target_run_us,
        orig_bin_bytes,
        target_bin_bytes,
        error,
        case_results: Vec::new(),
        sanitizer_report: None,
    }
}

fn fail_report(msg: String) -> VerifyReport {
    VerifyReport {
        success: false,
        orig_stdout: String::new(),
        target_stdout: String::new(),
        orig_compile_ms: 0,
        target_compile_ms: 0,
        orig_run_us: 0,
        target_run_us: 0,
        orig_bin_bytes: 0,
        target_bin_bytes: 0,
        error: Some(msg),
        case_results: Vec::new(),
        sanitizer_report: None,
    }
}

#[allow(unused_mut)]
fn new_cmd<S: AsRef<std::ffi::OsStr>>(program: S) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    let exe_name = if cfg!(windows) && !name.ends_with(".exe") {
        format!("{}.exe", name)
    } else {
        name.to_string()
    };
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(&exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn find_compiler(name: &str) -> PathBuf {
    if let Some(p) = find_in_path(name) {
        return p;
    }
    #[cfg(not(windows))]
    {
        for dir in ["/opt/homebrew/bin", "/usr/local/bin"] {
            let candidate = Path::new(dir).join(name);
            if candidate.is_file() {
                return candidate;
            }
        }
    }
    if name == "rustc" {
        if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
            let bin = if cfg!(windows) { "rustc.exe" } else { "rustc" };
            let cargo_rustc = PathBuf::from(home).join(".cargo").join("bin").join(bin);
            if cargo_rustc.is_file() {
                return cargo_rustc;
            }
        }
    } else if name == "clang++" {
        if cfg!(windows) {
            let llvm_clang = PathBuf::from(r"C:\Program Files\LLVM\bin\clang++.exe");
            if llvm_clang.is_file() {
                return llvm_clang;
            }
            if let Some(gpp) = find_in_path("g++") {
                return gpp;
            }
        } else {
            let sys_clang = PathBuf::from("/usr/bin/clang++");
            if sys_clang.is_file() {
                return sys_clang;
            }
            if let Some(gpp) = find_in_path("g++") {
                return gpp;
            }
        }
    }
    PathBuf::from(name)
}

#[allow(dead_code)]
fn compile_file(src: &Path, out: &Path, lang: Language, std_flag: &str) -> (u128, Option<String>) {
    compile_file_with_ctx(src, out, lang, std_flag, &BTreeMap::new(), &[])
}

fn compile_file_with_ctx(
    src: &Path,
    out: &Path,
    lang: Language,
    std_flag: &str,
    cpp_defines: &BTreeMap<String, Option<String>>,
    cpp_include_dirs: &[PathBuf],
) -> (u128, Option<String>) {
    let t0 = Instant::now();
    let output = match lang {
        Language::Rust => new_cmd(find_compiler("rustc"))
            .arg("-O")
            .arg(src)
            .arg("-o")
            .arg(out)
            .output(),
        Language::Cpp => {
            let mut cmd = new_cmd(find_compiler("clang++"));
            cmd.arg(std_flag).arg("-O2").arg("-Wall").arg("-Wextra");
            for (k, v) in cpp_defines {
                match v {
                    Some(val) => {
                        cmd.arg(format!("-D{}={}", k, val));
                    }
                    None => {
                        cmd.arg(format!("-D{}", k));
                    }
                }
            }
            for inc in cpp_include_dirs {
                cmd.arg("-I").arg(inc);
            }
            cmd.arg(src).arg("-o").arg(out).output()
        }
    };
    let ms = t0.elapsed().as_millis();

    match output {
        Ok(o) if o.status.success() => (ms, None),
        Ok(o) => (ms, Some(String::from_utf8_lossy(&o.stderr).into_owned())),
        Err(e) => (ms, Some(format!("Failed to invoke compiler: {}", e))),
    }
}

fn run_binary_timed(bin: &Path) -> Result<(String, u128), String> {
    let t0 = Instant::now();
    let output = new_cmd(bin)
        .output()
        .map_err(|e| format!("Failed to run binary: {}", e))?;
    let first_us = t0.elapsed().as_micros();
    if !output.status.success() {
        return Err(format!(
            "Exited with code {:?}: {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();

    let run_us = if first_us < 40_000 {
        let mut samples = vec![first_us];
        for _ in 0..2 {
            let t = Instant::now();
            if let Ok(o) = new_cmd(bin).output() {
                if o.status.success() {
                    samples.push(t.elapsed().as_micros());
                }
            }
        }
        samples.sort_unstable();
        samples[samples.len() / 2]
    } else {
        first_us
    };

    Ok((stdout, run_us))
}

fn run_binary_with_stdin(bin: &Path, stdin_data: &str) -> Result<(String, i32, u128), String> {
    let t0 = Instant::now();
    let mut child = new_cmd(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn binary: {}", e))?;
    if let Some(mut sin) = child.stdin.take() {
        let _ = sin.write_all(stdin_data.as_bytes());
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("Failed waiting on binary: {}", e))?;
    let elapsed_us = t0.elapsed().as_micros();
    let code = output.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok((stdout, code, elapsed_us))
}

fn run_sanitizers_and_miri(
    tmp_dir: &Path,
    cpp_src: &Path,
    rust_src: &Path,
    std_flag: &str,
    cases: &[(String, String)],
) -> SanitizerReport {
    let mut rep = SanitizerReport::default();

    // 1. C++ ASan + UBSan
    let bin_ext = if cfg!(windows) { ".exe" } else { "" };
    let san_bin = tmp_dir.join(format!("cpp_san_bin{}", bin_ext));
    let cpp_comp = new_cmd(find_compiler("clang++"))
        .arg(std_flag)
        .arg("-O1")
        .arg("-g")
        .arg("-fno-omit-frame-pointer")
        .arg("-fsanitize=address,undefined")
        .arg(cpp_src)
        .arg("-o")
        .arg(&san_bin)
        .output();
    match cpp_comp {
        Ok(o) if o.status.success() => {
            rep.cpp_sanitizer_ran = true;
            let run_inputs: Vec<&str> = if cases.is_empty() {
                vec![""]
            } else {
                cases.iter().map(|(_, inp)| inp.as_str()).collect()
            };
            let mut all_ok = true;
            let mut err_msgs = Vec::new();
            for inp in run_inputs {
                let mut cmd = new_cmd(&san_bin);
                #[cfg(target_os = "macos")]
                cmd.env("ASAN_OPTIONS", "detect_leaks=0");
                let mut child = match cmd
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                {
                    Ok(c) => c,
                    Err(e) => {
                        all_ok = false;
                        err_msgs.push(format!("spawn error: {}", e));
                        break;
                    }
                };
                if let Some(mut sin) = child.stdin.take() {
                    let _ = sin.write_all(inp.as_bytes());
                }
                if let Ok(out) = child.wait_with_output() {
                    if !out.status.success() {
                        let stderr = String::from_utf8_lossy(&out.stderr);
                        if stderr.contains("AddressSanitizer")
                            || stderr.contains("UndefinedBehaviorSanitizer")
                            || stderr.contains("runtime error:")
                        {
                            all_ok = false;
                            err_msgs.push(stderr.trim().to_string());
                        }
                    }
                }
            }
            rep.cpp_sanitizer_passed = all_ok;
            rep.cpp_sanitizer_message = if all_ok {
                "ASan + UBSan passed with 0 errors".to_string()
            } else {
                err_msgs.join("\n")
            };
        }
        Ok(o) => {
            let stderr = String::from_utf8_lossy(&o.stderr);
            rep.cpp_sanitizer_ran = false;
            rep.cpp_sanitizer_passed = true;
            rep.cpp_sanitizer_message = format!(
                "Warning: ASan/UBSan unsupported or compile skipped ({})",
                stderr.lines().next().unwrap_or("compiler rejected -fsanitize=address,undefined")
            );
        }
        Err(e) => {
            rep.cpp_sanitizer_ran = false;
            rep.cpp_sanitizer_passed = true;
            rep.cpp_sanitizer_message = format!("Warning: C++ sanitizer skipped ({})", e);
        }
    }

    // 2. Optional Rust Miri
    let miri_probe = new_cmd("cargo").args(["miri", "--version"]).output();
    if let Ok(o) = miri_probe {
        if o.status.success() {
            rep.miri_available = true;
            let miri_dir = tmp_dir.join("miri_check");
            let miri_src = miri_dir.join("src");
            if fs::create_dir_all(&miri_src).is_ok() {
                let _ = fs::write(
                    miri_dir.join("Cargo.toml"),
                    "[package]\nname = \"oxide_miri_check\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
                );
                if let Ok(rs_code) = fs::read_to_string(rust_src) {
                    let _ = fs::write(miri_src.join("main.rs"), rs_code);
                    let mut mcmd = new_cmd("cargo");
                    mcmd.arg("miri").arg("run").current_dir(&miri_dir);
                    if let Ok(mout) = mcmd.output() {
                        rep.miri_ran = true;
                        rep.miri_passed = mout.status.success();
                        rep.miri_message = if rep.miri_passed {
                            "cargo miri passed with 0 UB".to_string()
                        } else {
                            String::from_utf8_lossy(&mout.stderr).trim().to_string()
                        };
                    }
                }
            }
        } else {
            rep.miri_available = false;
            rep.miri_message = "cargo miri not installed (skipped)".to_string();
        }
    } else {
        rep.miri_available = false;
        rep.miri_message = "cargo miri not installed (skipped)".to_string();
    }

    rep
}

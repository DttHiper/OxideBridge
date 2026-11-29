use crate::diagnostics::Language;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct VerifyReport {
    pub success: bool,
    pub orig_stdout: String,
    pub target_stdout: String,
    pub orig_compile_ms: u128,
    pub target_compile_ms: u128,
    pub error: Option<String>,
}

/// Compiles and executes both original and transpiled code, verifying identical stdout.
pub fn verify_equivalence(
    orig_code: &str,
    from: Language,
    target_code: &str,
    to: Language,
) -> VerifyReport {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_dir = std::env::temp_dir().join(format!(
        "oxide_bridge_verify_{}_{}",
        std::process::id(),
        nanos
    ));

    if let Err(e) = fs::create_dir_all(&tmp_dir) {
        return VerifyReport {
            success: false,
            orig_stdout: String::new(),
            target_stdout: String::new(),
            orig_compile_ms: 0,
            target_compile_ms: 0,
            error: Some(format!("Failed to create temp dir: {}", e)),
        };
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

    let (orig_compile_ms, orig_err) = compile_file(&orig_src, &orig_bin, from);
    if let Some(err) = orig_err {
        let _ = fs::remove_dir_all(&tmp_dir);
        return fail_report(format!(
            "Original {} compile failed:\n{}",
            from.display_name(),
            err
        ));
    }

    let (target_compile_ms, target_err) = compile_file(&target_src, &target_bin, to);
    if let Some(err) = target_err {
        let _ = fs::remove_dir_all(&tmp_dir);
        return fail_report(format!(
            "Transpiled {} compile failed:\n{}",
            to.display_name(),
            err
        ));
    }

    let orig_out = match run_binary(&orig_bin) {
        Ok(o) => o,
        Err(e) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Original execution failed: {}", e));
        }
    };

    let target_out = match run_binary(&target_bin) {
        Ok(o) => o,
        Err(e) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Transpiled execution failed: {}", e));
        }
    };

    let _ = fs::remove_dir_all(&tmp_dir);

    let orig_norm = orig_out.replace("\r\n", "\n");
    let target_norm = target_out.replace("\r\n", "\n");
    let success = orig_norm == target_norm;
    let error = if success {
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

    VerifyReport {
        success,
        orig_stdout: orig_out,
        target_stdout: target_out,
        orig_compile_ms,
        target_compile_ms,
        error,
    }
}

/// Compiles and executes a multi-file C++ project and its transpiled modular Rust crate,
/// verifying identical stdout.
pub fn verify_cpp_project_equivalence(
    cpp_files: &[crate::project::ProjectFile],
    rust_files: &[crate::project::ProjectFile],
) -> VerifyReport {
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
        .arg("-std=c++20")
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

    let orig_stdout = match run_binary(&orig_bin) {
        Ok(o) => o,
        Err(e) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return fail_report(format!("Original project execution failed: {}", e));
        }
    };
    let target_stdout = match run_binary(&target_bin) {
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
        error,
    }
}

fn fail_report(msg: String) -> VerifyReport {
    VerifyReport {
        success: false,
        orig_stdout: String::new(),
        target_stdout: String::new(),
        orig_compile_ms: 0,
        target_compile_ms: 0,
        error: Some(msg),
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

fn compile_file(src: &Path, out: &Path, lang: Language) -> (u128, Option<String>) {
    let t0 = Instant::now();
    let output = match lang {
        Language::Rust => new_cmd(find_compiler("rustc"))
            .arg("-O")
            .arg(src)
            .arg("-o")
            .arg(out)
            .output(),
        Language::Cpp => new_cmd(find_compiler("clang++"))
            .arg("-std=c++20")
            .arg("-O2")
            .arg("-Wall")
            .arg("-Wextra")
            .arg(src)
            .arg("-o")
            .arg(out)
            .output(),
    };
    let ms = t0.elapsed().as_millis();

    match output {
        Ok(o) if o.status.success() => (ms, None),
        Ok(o) => (ms, Some(String::from_utf8_lossy(&o.stderr).into_owned())),
        Err(e) => (ms, Some(format!("Failed to invoke compiler: {}", e))),
    }
}

fn run_binary(bin: &PathBuf) -> Result<String, String> {
    let output = new_cmd(bin)
        .output()
        .map_err(|e| format!("Failed to run binary: {}", e))?;
    if !output.status.success() {
        return Err(format!(
            "Exited with code {:?}: {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

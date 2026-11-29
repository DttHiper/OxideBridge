use crate::diagnostics::Language;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone)]
pub struct FormatResult {
    pub code: String,
    pub formatted: bool,
    pub tool: &'static str,
    pub message: Option<String>,
}

fn find_formatter_bin(name: &str) -> Option<PathBuf> {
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
    if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        let cargo_bin = PathBuf::from(home).join(".cargo").join("bin").join(&exe_name);
        if cargo_bin.is_file() {
            return Some(cargo_bin);
        }
    }
    #[cfg(not(windows))]
    {
        for dir in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"] {
            let candidate = Path::new(dir).join(&exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    #[cfg(windows)]
    {
        let llvm_bin = PathBuf::from(r"C:\Program Files\LLVM\bin").join(&exe_name);
        if llvm_bin.is_file() {
            return Some(llvm_bin);
        }
    }
    None
}

#[allow(unused_mut)]
fn new_cmd(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Formats `code` with `rustfmt` (for Rust) or `clang-format` (for C++) if available.
/// Never fails fatally: returns `formatted: false` with a descriptive message if missing or errored.
pub fn format_code(code: &str, lang: Language) -> FormatResult {
    let (tool, args): (&'static str, Vec<&str>) = match lang {
        Language::Rust => ("rustfmt", vec!["--edition", "2021"]),
        Language::Cpp => (
            "clang-format",
            vec!["--style={BasedOnStyle: LLVM, IndentWidth: 4, ColumnLimit: 100}"],
        ),
    };

    let Some(bin) = find_formatter_bin(tool) else {
        return FormatResult {
            code: code.to_string(),
            formatted: false,
            tool,
            message: Some(format!("{} not found on system", tool)),
        };
    };

    let mut child = match new_cmd(&bin)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return FormatResult {
                code: code.to_string(),
                formatted: false,
                tool,
                message: Some(format!("Failed to start {}: {}", tool, e)),
            };
        }
    };

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(code.as_bytes());
    }

    match child.wait_with_output() {
        Ok(out) if out.status.success() => {
            let formatted_code = String::from_utf8_lossy(&out.stdout).into_owned();
            FormatResult {
                code: if formatted_code.is_empty() {
                    code.to_string()
                } else {
                    formatted_code
                },
                formatted: true,
                tool,
                message: None,
            }
        }
        Ok(out) => FormatResult {
            code: code.to_string(),
            formatted: false,
            tool,
            message: Some(String::from_utf8_lossy(&out.stderr).trim().to_string()),
        },
        Err(e) => FormatResult {
            code: code.to_string(),
            formatted: false,
            tool,
            message: Some(format!("{} failed: {}", tool, e)),
        },
    }
}

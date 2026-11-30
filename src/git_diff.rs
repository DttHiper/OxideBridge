use crate::diagnostics::Language;
use crate::frontend::cpp::preproc::scan_directives;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct GitDiffSelection {
    pub repo_root: PathBuf,
    pub changed_files: Vec<PathBuf>,
    pub dependent_files: Vec<PathBuf>,
    pub all_selected: Vec<PathBuf>,
}

fn is_supported_source(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .and_then(Language::from_extension)
        .is_some()
}

fn is_cpp_header(p: &Path) -> bool {
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(ext.as_str(), "h" | "hpp" | "hh" | "hxx")
}

/// Selects changed C++/Rust files from `git diff --name-only` (plus dependent files
/// when a `.h`/`.hpp` header changes in a multi-file C++ directory).
pub fn select_git_diff_files(
    target_path: &Path,
    git_ref: Option<&str>,
) -> Result<GitDiffSelection, String> {
    let probe = Command::new("git").arg("--version").output();
    match probe {
        Ok(o) if o.status.success() => {}
        _ => {
            return Err("`git` executable not found in PATH; cannot compute --git-diff.".to_string());
        }
    }

    let anchor_dir = if target_path.is_dir() {
        target_path.to_path_buf()
    } else {
        target_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."))
    };

    let top_out = Command::new("git")
        .arg("-C")
        .arg(&anchor_dir)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|e| format!("Failed to invoke git: {}", e))?;
    if !top_out.status.success() {
        return Err(format!(
            "Not a git repository (or git failed) at {}: {}",
            anchor_dir.display(),
            String::from_utf8_lossy(&top_out.stderr).trim()
        ));
    }
    let repo_root_raw = String::from_utf8_lossy(&top_out.stdout).trim().to_string();
    let repo_root = fs::canonicalize(&repo_root_raw).unwrap_or_else(|_| PathBuf::from(&repo_root_raw));
    let canon_target = fs::canonicalize(target_path).unwrap_or_else(|_| target_path.to_path_buf());

    let mut rel_paths: Vec<String> = Vec::new();
    if let Some(r) = git_ref.filter(|s| !s.trim().is_empty()) {
        let out = Command::new("git")
            .arg("-C")
            .arg(&repo_root)
            .args(["diff", "--name-only", r])
            .output()
            .map_err(|e| format!("Failed to run git diff: {}", e))?;
        if !out.status.success() {
            return Err(format!(
                "git diff --name-only {} failed: {}",
                r,
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let t = line.trim();
            if !t.is_empty() {
                rel_paths.push(t.to_string());
            }
        }
    } else {
        let head_out = Command::new("git")
            .arg("-C")
            .arg(&repo_root)
            .args(["diff", "--name-only", "HEAD"])
            .output()
            .map_err(|e| format!("Failed to run git diff: {}", e))?;
        if head_out.status.success() {
            for line in String::from_utf8_lossy(&head_out.stdout).lines() {
                let t = line.trim();
                if !t.is_empty() {
                    rel_paths.push(t.to_string());
                }
            }
        } else {
            for args in [&["diff", "--name-only"][..], &["diff", "--cached", "--name-only"][..]] {
                if let Ok(o) = Command::new("git").arg("-C").arg(&repo_root).args(args).output() {
                    if o.status.success() {
                        for line in String::from_utf8_lossy(&o.stdout).lines() {
                            let t = line.trim();
                            if !t.is_empty() {
                                rel_paths.push(t.to_string());
                            }
                        }
                    }
                }
            }
        }
        if let Ok(untracked) = Command::new("git")
            .arg("-C")
            .arg(&repo_root)
            .args(["ls-files", "--others", "--exclude-standard"])
            .output()
        {
            if untracked.status.success() {
                for line in String::from_utf8_lossy(&untracked.stdout).lines() {
                    let t = line.trim();
                    if !t.is_empty() {
                        rel_paths.push(t.to_string());
                    }
                }
            }
        }
    }

    let mut changed_files: Vec<PathBuf> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    for rel in rel_paths {
        let abs = repo_root.join(&rel);
        let canon = fs::canonicalize(&abs).unwrap_or(abs);
        if !is_supported_source(&canon) {
            continue;
        }
        let matches_target = if canon_target.is_file() {
            canon == canon_target
        } else {
            canon.starts_with(&canon_target)
        };
        if matches_target && seen.insert(canon.clone()) {
            changed_files.push(canon);
        }
    }

    let mut dependent_files: Vec<PathBuf> = Vec::new();
    if canon_target.is_dir() && changed_files.iter().any(|p| is_cpp_header(p)) {
        let mut all_cpp: Vec<PathBuf> = Vec::new();
        collect_cpp_files(&canon_target, &mut all_cpp);

        // Map header filename/path -> list of files that #include it
        let mut rev_deps: HashMap<String, Vec<PathBuf>> = HashMap::new();
        for f in &all_cpp {
            if let Ok(src) = fs::read_to_string(f) {
                let dirs = scan_directives(&src);
                for inc in dirs.includes {
                    let inc_base = Path::new(&inc)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or(&inc)
                        .to_string();
                    rev_deps.entry(inc_base).or_default().push(f.clone());
                }
            }
        }

        let mut q: VecDeque<PathBuf> = changed_files
            .iter()
            .filter(|p| is_cpp_header(p))
            .cloned()
            .collect();
        while let Some(hdr) = q.pop_front() {
            let hdr_name = hdr
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            if let Some(users) = rev_deps.get(&hdr_name) {
                for u in users {
                    let cu = fs::canonicalize(u).unwrap_or_else(|_| u.clone());
                    if seen.insert(cu.clone()) {
                        dependent_files.push(cu.clone());
                        if is_cpp_header(&cu) {
                            q.push_back(cu);
                        }
                    }
                }
            }
        }
    }

    let mut all_selected = changed_files.clone();
    all_selected.extend(dependent_files.clone());
    all_selected.sort();

    Ok(GitDiffSelection {
        repo_root,
        changed_files,
        dependent_files,
        all_selected,
    })
}

fn collect_cpp_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if matches!(name, ".git" | "target" | "build" | "node_modules") {
                continue;
            }
            collect_cpp_files(&p, out);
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
                out.push(p);
            }
        }
    }
}

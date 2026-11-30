use crate::diagnostics::Language;
use crate::json::JsonValue;
use crate::project::ProjectFile;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditIssue {
    pub rule_id: String,
    pub severity: String,
    pub line: usize,
    pub message_en: String,
    pub message_tr: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileAuditReport {
    pub path: String,
    pub language: String,
    pub lines: usize,
    pub score: u8,
    pub difficulty: String,
    pub issues: Vec<AuditIssue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectAuditReport {
    pub root: String,
    pub total_files: usize,
    pub avg_score: u8,
    pub overall_difficulty: String,
    pub high_risk_files: usize,
    pub files: Vec<FileAuditReport>,
}

fn score_to_difficulty(score: u8) -> &'static str {
    if score >= 80 {
        "low"
    } else if score >= 55 {
        "medium"
    } else {
        "high"
    }
}

/// Audits a single C++ or Rust file for migration readiness (0-100 compatibility score + risks).
pub fn audit_code(path: &str, code: &str, lang: Language) -> FileAuditReport {
    let mut issues = Vec::new();
    let mut penalty: i32 = 0;
    let total_lines = code.lines().count().max(1);

    match lang {
        Language::Cpp => {
            for (idx, line) in code.lines().enumerate() {
                let lno = idx + 1;
                let t = line.trim();
                if t.starts_with("//") {
                    continue;
                }
                if t.starts_with('#') && (t.contains("##") || t.contains("__VA_ARGS__") || t.ends_with('\\')) {
                    penalty += 6;
                    issues.push(AuditIssue {
                        rule_id: "complex-macro".to_string(),
                        severity: "medium".to_string(),
                        line: lno,
                        message_en: "Complex preprocessor macro (token pasting / variadic / multiline)".to_string(),
                        message_tr: "Karmaşık ön-işlemci makrosu (## / __VA_ARGS__ / çok satırlı)".to_string(),
                    });
                }
                if t.contains("enable_if")
                    || t.contains("decltype(")
                    || t.contains("template<template")
                    || t.contains("template <template")
                    || t.contains("std::is_same")
                    || t.contains("if constexpr")
                    || t.contains("typename...")
                {
                    penalty += 9;
                    issues.push(AuditIssue {
                        rule_id: "heavy-template".to_string(),
                        severity: "high".to_string(),
                        line: lno,
                        message_en: "Advanced template metaprogramming / SFINAE construct".to_string(),
                        message_tr: "İleri düzey şablon metaprogramlama / SFINAE yapısı".to_string(),
                    });
                }
                if t.contains("reinterpret_cast")
                    || t.contains("void*")
                    || t.contains("malloc(")
                    || t.contains("free(")
                    || t.contains("memcpy(")
                    || t.contains("new (")
                {
                    penalty += 10;
                    issues.push(AuditIssue {
                        rule_id: "raw-pointer-memory".to_string(),
                        severity: "high".to_string(),
                        line: lno,
                        message_en: "Raw pointer cast, void*, or manual memory management".to_string(),
                        message_tr: "Ham işaretçi dönüşümü, void* veya manuel bellek yönetimi".to_string(),
                    });
                }
                if t.contains("goto ") || t.contains("asm(") || t.contains("__asm") || t.contains("va_list") {
                    penalty += 12;
                    issues.push(AuditIssue {
                        rule_id: "low-level-c".to_string(),
                        severity: "high".to_string(),
                        line: lno,
                        message_en: "Low-level C construct (goto / inline asm / va_list)".to_string(),
                        message_tr: "Düşük seviyeli C yapısı (goto / satır içi asm / va_list)".to_string(),
                    });
                }
                if t.contains("dynamic_cast<") || t.contains("union ") {
                    penalty += 5;
                    issues.push(AuditIssue {
                        rule_id: "rtti-or-union".to_string(),
                        severity: "medium".to_string(),
                        line: lno,
                        message_en: "RTTI dynamic_cast or untagged union requires manual review".to_string(),
                        message_tr: "RTTI dynamic_cast veya etiketsiz union inceleme gerektirir".to_string(),
                    });
                }
                if t.contains("try {") || t.contains("throw ") {
                    penalty += 2;
                    issues.push(AuditIssue {
                        rule_id: "cpp-exceptions".to_string(),
                        severity: "low".to_string(),
                        line: lno,
                        message_en: "C++ exception flow (mapped to Result<T, OxideError>)".to_string(),
                        message_tr: "C++ istisna akışı (Result<T, OxideError> olarak eşlenir)".to_string(),
                    });
                }
            }
        }
        Language::Rust => {
            for (idx, line) in code.lines().enumerate() {
                let lno = idx + 1;
                let t = line.trim();
                if t.starts_with("//") {
                    continue;
                }
                if t.contains("unsafe {") || t.contains("unsafe fn") || t.contains("unsafe impl") {
                    penalty += 10;
                    issues.push(AuditIssue {
                        rule_id: "unsafe-rust".to_string(),
                        severity: "high".to_string(),
                        line: lno,
                        message_en: "`unsafe` block/function requires careful C++ memory equivalence".to_string(),
                        message_tr: "`unsafe` blok/fonksiyon C++ bellek eşdeğerliği için dikkat gerektirir".to_string(),
                    });
                }
                if t.contains("*mut ") || t.contains("*const ") || t.contains("transmute") || t.contains("MaybeUninit") {
                    penalty += 8;
                    issues.push(AuditIssue {
                        rule_id: "raw-pointer-rust".to_string(),
                        severity: "high".to_string(),
                        line: lno,
                        message_en: "Raw pointer or low-level memory primitive".to_string(),
                        message_tr: "Ham işaretçi veya düşük seviyeli bellek ilkel yapısı".to_string(),
                    });
                }
                if t.contains("macro_rules!") {
                    penalty += 9;
                    issues.push(AuditIssue {
                        rule_id: "rust-macro".to_string(),
                        severity: "medium".to_string(),
                        line: lno,
                        message_en: "Declarative `macro_rules!` macro".to_string(),
                        message_tr: "Bildirimsel `macro_rules!` makrosu".to_string(),
                    });
                }
                if t.contains("async fn") || t.contains(".await") || t.contains("Pin<") {
                    penalty += 10;
                    issues.push(AuditIssue {
                        rule_id: "async-pin".to_string(),
                        severity: "high".to_string(),
                        line: lno,
                        message_en: "Async/await or Pin<T> requires manual C++ coroutine mapping".to_string(),
                        message_tr: "Async/await veya Pin<T> manuel C++ coroutine eşlemesi gerektirir".to_string(),
                    });
                }
                if t.contains("dyn ") || t.contains("extern \"C\"") {
                    penalty += 4;
                    issues.push(AuditIssue {
                        rule_id: "trait-object-ffi".to_string(),
                        severity: "low".to_string(),
                        line: lno,
                        message_en: "Trait object (`dyn`) or `extern \"C\"` boundary".to_string(),
                        message_tr: "Trait nesnesi (`dyn`) veya `extern \"C\"` sınırı".to_string(),
                    });
                }
            }
        }
    }

    let score = (100 - penalty).clamp(10, 100) as u8;
    let difficulty = score_to_difficulty(score).to_string();
    FileAuditReport {
        path: path.to_string(),
        language: lang.display_name().to_string(),
        lines: total_lines,
        score,
        difficulty,
        issues,
    }
}

/// Audits an in-memory slice of `ProjectFile` entries.
pub fn audit_project_files(root: &str, files: &[ProjectFile]) -> ProjectAuditReport {
    let mut reports = Vec::new();
    for f in files {
        let ext = Path::new(&f.path)
            .extension()
            .and_then(|e| e.to_str())
            .and_then(Language::from_extension);
        if let Some(lang) = ext {
            reports.push(audit_code(&f.path, &f.content, lang));
        }
    }
    build_project_report(root, reports)
}

/// Audits a file or directory on disk for migration readiness.
pub fn audit_path(path: &Path, ignore_dirs: &[String]) -> Result<ProjectAuditReport, String> {
    if !path.exists() {
        return Err(format!("Path does not exist: {}", path.display()));
    }
    let mut reports = Vec::new();
    if path.is_file() {
        let lang = path
            .extension()
            .and_then(|e| e.to_str())
            .and_then(Language::from_extension)
            .ok_or_else(|| format!("Unsupported file extension: {}", path.display()))?;
        let code = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("file")
            .to_string();
        reports.push(audit_code(&name, &code, lang));
    } else {
        let mut files: Vec<PathBuf> = Vec::new();
        collect_audit_files(path, ignore_dirs, &mut files);
        files.sort();
        if files.is_empty() {
            return Err(format!("No C++ or Rust source files found in {}", path.display()));
        }
        for p in files {
            let Some(lang) = p
                .extension()
                .and_then(|e| e.to_str())
                .and_then(Language::from_extension)
            else {
                continue;
            };
            if let Ok(code) = fs::read_to_string(&p) {
                let rel = p
                    .strip_prefix(path)
                    .unwrap_or(&p)
                    .to_string_lossy()
                    .replace('\\', "/");
                reports.push(audit_code(&rel, &code, lang));
            }
        }
    }
    Ok(build_project_report(&path.display().to_string(), reports))
}

fn collect_audit_files(dir: &Path, ignore_dirs: &[String], out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if ignore_dirs.iter().any(|ig| ig == name) || name == ".git" || name == "target" {
                continue;
            }
            collect_audit_files(&p, ignore_dirs, out);
        } else if p.is_file() {
            if p
                .extension()
                .and_then(|e| e.to_str())
                .and_then(Language::from_extension)
                .is_some()
            {
                out.push(p);
            }
        }
    }
}

fn build_project_report(root: &str, files: Vec<FileAuditReport>) -> ProjectAuditReport {
    let total_files = files.len();
    let sum: usize = files.iter().map(|f| f.score as usize).sum();
    let avg_score = if total_files > 0 {
        (sum / total_files) as u8
    } else {
        100
    };
    let high_risk_files = files.iter().filter(|f| f.difficulty == "high").count();
    let overall_difficulty = score_to_difficulty(avg_score).to_string();
    ProjectAuditReport {
        root: root.to_string(),
        total_files,
        avg_score,
        overall_difficulty,
        high_risk_files,
        files,
    }
}

/// Formats a CLI table for `oxide-bridge audit`.
pub fn format_audit_table(rep: &ProjectAuditReport) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "OxideBridge Migration Audit: {} ({} files, avg score: {}/100, difficulty: {}, high-risk: {})",
        rep.root,
        rep.total_files,
        rep.avg_score,
        rep.overall_difficulty.to_uppercase(),
        rep.high_risk_files
    );
    let _ = writeln!(
        out,
        "{:<42} {:<6} {:>5} {:<8} {:>6}  {}",
        "FILE", "LANG", "SCORE", "DIFF", "RISKS", "TOP FINDING"
    );
    let _ = writeln!(out, "{}", "-".repeat(96));
    for f in &rep.files {
        let top = f
            .issues
            .first()
            .map(|i| format!("L{}: {}", i.line, i.message_en))
            .unwrap_or_else(|| "Clean".to_string());
        let _ = writeln!(
            out,
            "{:<42} {:<6} {:>5} {:<8} {:>6}  {}",
            truncate_str(&f.path, 42),
            f.language,
            f.score,
            f.difficulty,
            f.issues.len(),
            truncate_str(&top, 45)
        );
    }
    out
}

fn truncate_str(s: &str, max_len: usize) -> String {
    if s.chars().count() <= max_len {
        s.to_string()
    } else {
        let prefix: String = s.chars().take(max_len.saturating_sub(3)).collect();
        format!("{}...", prefix)
    }
}

/// Serializes `ProjectAuditReport` to `JsonValue`.
pub fn audit_report_to_json(rep: &ProjectAuditReport) -> JsonValue {
    JsonValue::Object(vec![
        ("ok".into(), JsonValue::Bool(true)),
        ("root".into(), JsonValue::Str(rep.root.clone())),
        ("total_files".into(), JsonValue::Number(rep.total_files as f64)),
        ("avg_score".into(), JsonValue::Number(rep.avg_score as f64)),
        (
            "overall_difficulty".into(),
            JsonValue::Str(rep.overall_difficulty.clone()),
        ),
        (
            "high_risk_files".into(),
            JsonValue::Number(rep.high_risk_files as f64),
        ),
        (
            "files".into(),
            JsonValue::Array(
                rep.files
                    .iter()
                    .map(|f| {
                        JsonValue::Object(vec![
                            ("path".into(), JsonValue::Str(f.path.clone())),
                            ("language".into(), JsonValue::Str(f.language.clone())),
                            ("lines".into(), JsonValue::Number(f.lines as f64)),
                            ("score".into(), JsonValue::Number(f.score as f64)),
                            ("difficulty".into(), JsonValue::Str(f.difficulty.clone())),
                            (
                                "issues".into(),
                                JsonValue::Array(
                                    f.issues
                                        .iter()
                                        .map(|iss| {
                                            JsonValue::Object(vec![
                                                ("rule_id".into(), JsonValue::Str(iss.rule_id.clone())),
                                                ("severity".into(), JsonValue::Str(iss.severity.clone())),
                                                ("line".into(), JsonValue::Number(iss.line as f64)),
                                                ("message_en".into(), JsonValue::Str(iss.message_en.clone())),
                                                ("message_tr".into(), JsonValue::Str(iss.message_tr.clone())),
                                            ])
                                        })
                                        .collect(),
                                ),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

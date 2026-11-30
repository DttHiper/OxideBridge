use crate::diagnostics::Language;
use crate::project::ProjectFile;

#[derive(Debug, Clone)]
pub struct QuickFix {
    pub rule_id: String,
    pub line: usize,
    pub message_en: String,
    pub message_tr: String,
    pub original_snippet: String,
    pub suggested_fix: String,
}

#[derive(Debug, Clone)]
pub struct QualityReport {
    pub score: u8,
    pub grade: &'static str,
    pub kind: &'static str,
    pub unsafe_blocks: usize,
    pub raw_pointers: usize,
    pub clone_calls: usize,
    pub raw_allocs: usize,
    pub modern_constructs: usize,
    pub summary: String,
    pub warnings: Vec<String>,
    pub quick_fixes: Vec<QuickFix>,
}

fn score_to_grade(score: u8) -> &'static str {
    match score {
        95..=100 => "A+",
        85..=94 => "A",
        75..=84 => "B",
        60..=74 => "C",
        _ => "D",
    }
}

fn count_occurrences(haystack: &str, needle: &str) -> usize {
    haystack.match_indices(needle).count()
}

/// Computes a Safety (Rust) or Modernity (C++) score and diagnostic warnings.
pub fn analyze_code(code: &str, lang: Language, strict_safe: bool) -> QualityReport {
    let mut unsafe_blocks = 0usize;
    let mut raw_pointers = 0usize;
    let mut clone_calls = 0usize;
    let mut raw_allocs = 0usize;
    let mut modern_constructs = 0usize;
    let mut warnings = Vec::new();
    let mut quick_fixes = Vec::new();

    match lang {
        Language::Rust => {
            for (idx, line) in code.lines().enumerate() {
                let lno = idx + 1;
                let trimmed = line.trim();
                if trimmed.starts_with("//") {
                    continue;
                }
                let u_cnt = count_occurrences(trimmed, "unsafe {") + count_occurrences(trimmed, "unsafe fn");
                if u_cnt > 0 {
                    unsafe_blocks += u_cnt;
                    if strict_safe || warnings.len() < 8 {
                        warnings.push(format!("line {}: unsafe block/function", lno));
                    }
                    if trimmed.contains(".add(") || trimmed.contains(".offset(") {
                        quick_fixes.push(QuickFix {
                            rule_id: "raw-ptr-loop".to_string(),
                            line: lno,
                            message_en: "Replace raw pointer arithmetic with safe slice indexing or iterators".to_string(),
                            message_tr: "Ham işaretçi aritmetiğini güvenli dilim (slice) veya yineleyici (iterator) ile değiştirin".to_string(),
                            original_snippet: trimmed.to_string(),
                            suggested_fix: format!("// Safe slice/iterator alternative recommended: {}", trimmed.replace("unsafe {", "{ /* safe slice */")),
                        });
                    } else if let Some(pos) = trimmed.find("unsafe {") {
                        if let Some(end) = trimmed[pos..].rfind('}') {
                            let inner = trimmed[pos + 8..pos + end].trim();
                            quick_fixes.push(QuickFix {
                                rule_id: "unsafe-block".to_string(),
                                line: lno,
                                message_en: "Review and remove unnecessary `unsafe` block using safe Rust".to_string(),
                                message_tr: "Gereksiz `unsafe` bloğunu güvenli Rust ile değiştirin".to_string(),
                                original_snippet: trimmed[pos..=pos + end].to_string(),
                                suggested_fix: format!("{{ {} }}", inner),
                            });
                        }
                    }
                }
                let p_cnt = count_occurrences(trimmed, "*mut ") + count_occurrences(trimmed, "*const ");
                if p_cnt > 0 {
                    raw_pointers += p_cnt;
                    if strict_safe && warnings.len() < 8 {
                        warnings.push(format!("line {}: raw pointer (*mut/*const)", lno));
                    }
                }
                let c_cnt = count_occurrences(trimmed, ".clone()");
                clone_calls += c_cnt;
                if c_cnt > 0 {
                    if trimmed.contains(".to_string().clone()") {
                        quick_fixes.push(QuickFix {
                            rule_id: "redundant-clone".to_string(),
                            line: lno,
                            message_en: "Remove redundant `.clone()` after `.to_string()`".to_string(),
                            message_tr: "`.to_string()` sonrasındaki gereksiz `.clone()` çağrısını kaldırın".to_string(),
                            original_snippet: ".to_string().clone()".to_string(),
                            suggested_fix: ".to_string()".to_string(),
                        });
                    } else if let Some(pos) = trimmed.find(".clone()") {
                        let before = &trimmed[..pos];
                        let ident_start = before
                            .rfind(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                            .map(|i| i + 1)
                            .unwrap_or(0);
                        let ident = &before[ident_start..];
                        if !ident.is_empty() {
                            quick_fixes.push(QuickFix {
                                rule_id: "redundant-clone".to_string(),
                                line: lno,
                                message_en: format!("Avoid `.clone()` on `{}` by borrowing or moving directly", ident),
                                message_tr: format!("`{}` üzerinde `.clone()` yerine doğrudan ödünç alma veya taşıma kullanın", ident),
                                original_snippet: format!("{}.clone()", ident),
                                suggested_fix: ident.to_string(),
                            });
                        }
                    }
                }
                if trimmed.contains("Vec::")
                    || trimmed.contains("Option<")
                    || trimmed.contains("Result<")
                    || trimmed.contains("Box::new")
                    || trimmed.contains("String::")
                {
                    modern_constructs += 1;
                }
            }

            let mut penalty: i32 = 0;
            let unsafe_weight = if strict_safe { 18 } else { 10 };
            let ptr_weight = if strict_safe { 10 } else { 5 };
            penalty += (unsafe_blocks as i32) * unsafe_weight;
            penalty += (raw_pointers as i32) * ptr_weight;
            penalty += ((clone_calls as i32) / 3).min(10);
            let raw_score = (100 - penalty).clamp(15, 100) as u8;
            let grade = score_to_grade(raw_score);
            let summary = if unsafe_blocks == 0 && raw_pointers == 0 {
                format!("100% safe idiomatic Rust ({} clones)", clone_calls)
            } else {
                format!(
                    "{} unsafe, {} raw ptrs, {} clones",
                    unsafe_blocks, raw_pointers, clone_calls
                )
            };

            QualityReport {
                score: raw_score,
                grade,
                kind: "safety",
                unsafe_blocks,
                raw_pointers,
                clone_calls,
                raw_allocs,
                modern_constructs,
                summary,
                warnings,
                quick_fixes,
            }
        }
        Language::Cpp => {
            for (idx, line) in code.lines().enumerate() {
                let lno = idx + 1;
                let trimmed = line.trim();
                if trimmed.starts_with("//") {
                    continue;
                }
                let alloc_cnt = count_occurrences(trimmed, "malloc(")
                    + count_occurrences(trimmed, "free(")
                    + count_occurrences(trimmed, " new ");
                if alloc_cnt > 0 {
                    raw_allocs += alloc_cnt;
                    if warnings.len() < 8 {
                        warnings.push(format!("line {}: manual heap allocation (new/malloc)", lno));
                    }
                    if let Some(pos) = trimmed.find(" new ") {
                        let after = trimmed[pos + 5..].trim_end_matches(';').trim();
                        if let Some(paren) = after.find('(') {
                            let ty_name = after[..paren].trim();
                            let args = &after[paren..];
                            quick_fixes.push(QuickFix {
                                rule_id: "raw-alloc".to_string(),
                                line: lno,
                                message_en: format!("Prefer `std::make_unique<{}>` over raw `new`", ty_name),
                                message_tr: format!("Ham `new` yerine `std::make_unique<{}>` kullanın", ty_name),
                                original_snippet: format!("new {}", after),
                                suggested_fix: format!("std::make_unique<{}>{}", ty_name, args),
                            });
                        }
                    }
                }
                if trimmed.contains("reinterpret_cast") || trimmed.contains("void*") {
                    raw_pointers += 1;
                    if warnings.len() < 8 {
                        warnings.push(format!("line {}: low-level cast or void*", lno));
                    }
                }
                if trimmed.contains("std::vector")
                    || trimmed.contains("std::unique_ptr")
                    || trimmed.contains("std::shared_ptr")
                    || trimmed.contains("std::optional")
                    || trimmed.contains("std::variant")
                    || trimmed.contains("std::string")
                    || trimmed.contains("constexpr")
                {
                    modern_constructs += 1;
                }
            }

            let mut penalty: i32 = 0;
            penalty += (raw_allocs as i32) * 14;
            penalty += (raw_pointers as i32) * 8;
            let bonus = (modern_constructs as i32).min(10);
            let raw_score = (95 - penalty + bonus.min(5)).clamp(20, 100) as u8;
            let grade = score_to_grade(raw_score);
            let summary = format!(
                "{} modern STL constructs, {} raw allocs",
                modern_constructs, raw_allocs
            );

            QualityReport {
                score: raw_score,
                grade,
                kind: "modernity",
                unsafe_blocks,
                raw_pointers,
                clone_calls,
                raw_allocs,
                modern_constructs,
                summary,
                warnings,
                quick_fixes,
            }
        }
    }
}

/// Applies a single `QuickFix` on the given 1-based line number.
pub fn apply_quick_fix(
    code: &str,
    line: usize,
    original_snippet: &str,
    suggested_fix: &str,
) -> Result<String, String> {
    if line == 0 {
        return Err("Line number must be >= 1".to_string());
    }
    let mut lines: Vec<String> = code.lines().map(str::to_string).collect();
    if line > lines.len() {
        return Err(format!("Line {} out of range (total {})", line, lines.len()));
    }
    let idx = line - 1;
    if !lines[idx].contains(original_snippet) {
        return Err(format!("Snippet not found on line {}", line));
    }
    lines[idx] = lines[idx].replacen(original_snippet, suggested_fix, 1);
    let mut out = lines.join("\n");
    if code.ends_with('\n') {
        out.push('\n');
    }
    Ok(out)
}

/// Computes an aggregate Safety/Modernity report across all output files of a multi-file project.
pub fn analyze_project_files(files: &[ProjectFile], lang: Language, strict_safe: bool) -> QualityReport {
    let mut combined = String::new();
    for f in files {
        let lower = f.path.to_ascii_lowercase();
        let matches = match lang {
            Language::Rust => lower.ends_with(".rs"),
            Language::Cpp => {
                lower.ends_with(".h")
                    || lower.ends_with(".hpp")
                    || lower.ends_with(".cpp")
                    || lower.ends_with(".cc")
            }
        };
        if matches {
            combined.push_str(&f.content);
            combined.push('\n');
        }
    }
    analyze_code(&combined, lang, strict_safe)
}

use crate::diagnostics::Language;
use crate::project::ProjectFile;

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
                }
                let p_cnt = count_occurrences(trimmed, "*mut ") + count_occurrences(trimmed, "*const ");
                if p_cnt > 0 {
                    raw_pointers += p_cnt;
                    if strict_safe && warnings.len() < 8 {
                        warnings.push(format!("line {}: raw pointer (*mut/*const)", lno));
                    }
                }
                clone_calls += count_occurrences(trimmed, ".clone()");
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
            }
        }
    }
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

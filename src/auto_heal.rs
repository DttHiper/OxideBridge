use crate::diagnostics::Language;
use crate::verifier::{verify_equivalence_with_options, VerifyOptions, VerifyReport};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealAction {
    pub attempt: usize,
    pub rule_id: String,
    pub line: Option<usize>,
    pub description_en: String,
    pub description_tr: String,
}

#[derive(Debug, Clone)]
pub struct AutoHealResult {
    pub code: String,
    pub attempts: usize,
    pub healed: bool,
    pub actions: Vec<HealAction>,
    pub report: VerifyReport,
}

/// Runs equivalence verification and, if the transpiled target fails to compile,
/// applies up to `max_attempts` deterministic compiler-stderr-driven repair passes.
pub fn verify_with_auto_heal(
    orig_code: &str,
    from: Language,
    target_code: &str,
    to: Language,
    vopts: &VerifyOptions,
    max_attempts: usize,
) -> AutoHealResult {
    let mut current = target_code.to_string();
    let mut actions = Vec::new();
    let mut attempts = 0usize;
    let limit = max_attempts.min(3);

    let mut report = verify_equivalence_with_options(orig_code, from, &current, to, vopts);
    if report.success {
        return AutoHealResult {
            code: current,
            attempts: 0,
            healed: false,
            actions,
            report,
        };
    }

    for attempt in 1..=limit {
        let Some(ref err_text) = report.error else {
            break;
        };
        let is_target_compile_err = err_text.contains("Transpiled ") && err_text.contains("compile failed:");
        if !is_target_compile_err {
            break;
        }
        attempts = attempt;
        let (patched, mut step_actions) = apply_deterministic_heal_pass(&current, to, err_text, attempt);
        if step_actions.is_empty() || patched == current {
            break;
        }
        current = patched;
        actions.append(&mut step_actions);
        report = verify_equivalence_with_options(orig_code, from, &current, to, vopts);
        if report.success {
            return AutoHealResult {
                code: current,
                attempts,
                healed: true,
                actions,
                report,
            };
        }
    }

    AutoHealResult {
        code: current,
        attempts,
        healed: report.success && !actions.is_empty(),
        actions,
        report,
    }
}

/// Applies one deterministic repair pass based on `rustc` or `clang++`/`g++` stderr.
pub fn apply_deterministic_heal_pass(
    code: &str,
    target_lang: Language,
    stderr: &str,
    attempt: usize,
) -> (String, Vec<HealAction>) {
    match target_lang {
        Language::Rust => heal_rust_from_stderr(code, stderr, attempt),
        Language::Cpp => heal_cpp_from_stderr(code, stderr, attempt),
    }
}

fn heal_rust_from_stderr(code: &str, stderr: &str, attempt: usize) -> (String, Vec<HealAction>) {
    let mut lines: Vec<String> = code.lines().map(str::to_string).collect();
    let trailing_nl = code.ends_with('\n');
    let mut actions = Vec::new();

    // 1. Missing `mut` on local `let` or function param
    if let Some(var_name) = extract_backtick_ident_after(stderr, "cannot borrow `")
        .filter(|_| stderr.contains("as mutable, as it is not declared as mutable"))
        .or_else(|| {
            extract_backtick_ident_after(stderr, "cannot assign twice to immutable variable `")
        })
        .or_else(|| {
            extract_backtick_ident_after(stderr, "cannot assign to immutable borrowed content")
        })
    {
        let err_line = extract_rustc_line_near(stderr, "cannot borrow")
            .or_else(|| extract_rustc_line_near(stderr, "cannot assign"))
            .unwrap_or(lines.len());
        if let Some(decl_line) = find_let_decl_above(&lines, err_line, &var_name) {
            let idx = decl_line - 1;
            let pat_typed = format!("let {}:", var_name);
            let pat_untyped = format!("let {} ", var_name);
            let pat_eq = format!("let {}=", var_name);
            let mut changed = false;
            if lines[idx].contains(&pat_typed) {
                lines[idx] = lines[idx].replacen(&pat_typed, &format!("let mut {}:", var_name), 1);
                changed = true;
            } else if lines[idx].contains(&pat_untyped) {
                lines[idx] = lines[idx].replacen(&pat_untyped, &format!("let mut {} ", var_name), 1);
                changed = true;
            } else if lines[idx].contains(&pat_eq) {
                lines[idx] = lines[idx].replacen(&pat_eq, &format!("let mut {}=", var_name), 1);
                changed = true;
            }
            if changed {
                actions.push(HealAction {
                    attempt,
                    rule_id: "missing-mut".to_string(),
                    line: Some(decl_line),
                    description_en: format!("Added `mut` to variable `{}`", var_name),
                    description_tr: format!("`{}` değişkenine `mut` eklendi", var_name),
                });
            }
        } else if let Some(fn_line) = find_enclosing_fn_line(&lines, err_line) {
            let idx = fn_line - 1;
            let pat = format!("{}: ", var_name);
            if lines[idx].contains(&pat) && !lines[idx].contains(&format!("mut {}:", var_name)) {
                lines[idx] = lines[idx].replacen(&pat, &format!("mut {}: ", var_name), 1);
                actions.push(HealAction {
                    attempt,
                    rule_id: "missing-mut".to_string(),
                    line: Some(fn_line),
                    description_en: format!("Added `mut` to parameter `{}`", var_name),
                    description_tr: format!("`{}` parametresine `mut` eklendi", var_name),
                });
            }
        }
    }

    // 2. Borrowed `&` parameter needs `&mut`
    if stderr.contains("is behind a `&` reference") {
        if let Some(err_line) = extract_rustc_line_near(stderr, "is behind a `&` reference") {
            if let Some(fn_line) = find_enclosing_fn_line(&lines, err_line) {
                let idx = fn_line - 1;
                if let Some(var_name) = extract_backtick_ident_after(stderr, "cannot borrow `*") {
                    let pat = format!("{}: &", var_name);
                    if lines[idx].contains(&pat) && !lines[idx].contains(&format!("{}: &mut ", var_name)) {
                        lines[idx] = lines[idx].replacen(&pat, &format!("{}: &mut ", var_name), 1);
                        actions.push(HealAction {
                            attempt,
                            rule_id: "mut-ref-param".to_string(),
                            line: Some(fn_line),
                            description_en: format!("Upgraded parameter `{}` from `&` to `&mut`", var_name),
                            description_tr: format!("`{}` parametresi `&` yerine `&mut` yapıldı", var_name),
                        });
                    }
                }
            }
        }
    }

    // 3. Use of moved value -> insert `.clone()` at move site
    if (stderr.contains("use of moved value:") || stderr.contains("borrow of moved value:"))
        && actions.is_empty()
    {
        let var_name = extract_backtick_ident_after(stderr, "use of moved value: `")
            .or_else(|| extract_backtick_ident_after(stderr, "borrow of moved value: `"));
        if let Some(vname) = var_name {
            // rustc points the main arrow at the later use. Follow the numbered
            // source line immediately preceding the move annotation instead.
            let move_line = stderr.lines().take_while(|line| !line.contains("value moved here"))
                .filter_map(|line| line.split_once('|')?.0.trim().parse::<usize>().ok())
                .last()
                .filter(|_| stderr.contains("value moved here"));
            if let Some(ml) = move_line {
                if ml >= 1 && ml <= lines.len() {
                    let idx = ml - 1;
                    if let Some(patched) = replace_ident_with_clone(&lines[idx], &vname) {
                        lines[idx] = patched;
                        actions.push(HealAction {
                            attempt,
                            rule_id: "use-of-moved-value".to_string(),
                            line: Some(ml),
                            description_en: format!("Cloned `{}` at move site to prevent use-after-move", vname),
                            description_tr: format!("Taşınma sonrası kullanım hatasını önlemek için `{}` kopyalandı (`.clone()`)", vname),
                        });
                    }
                }
            }
        }
    }

    // 4. Missing lifetime specifier
    if stderr.contains("missing lifetime specifier") && actions.is_empty() {
        if let Some(err_line) = extract_rustc_line_near(stderr, "missing lifetime specifier") {
            if let Some(fn_line) = find_enclosing_fn_line(&lines, err_line) {
                let idx = fn_line - 1;
                if let Some(patched) = add_explicit_lifetime_to_fn_line(&lines[idx]) {
                    lines[idx] = patched;
                    actions.push(HealAction {
                        attempt,
                        rule_id: "missing-lifetime".to_string(),
                        line: Some(fn_line),
                        description_en: "Added explicit `'a` lifetime parameter to function signature".to_string(),
                        description_tr: "Fonksiyon imzasına açık `'a` ömür parametresi eklendi".to_string(),
                    });
                }
            }
        }
    }

    // 5. Mismatched types (numeric cast or String/&str or Vec/&[T])
    if stderr.contains("mismatched types") && actions.is_empty() {
        if let Some(err_line) = extract_rustc_line_near(stderr, "mismatched types") {
            if err_line >= 1 && err_line <= lines.len() {
                if let Some((expected_ty, found_ty)) = extract_expected_found_types(stderr) {
                    let idx = err_line - 1;
                    let orig_line = lines[idx].clone();
                    if is_rust_numeric(&expected_ty) && is_rust_numeric(&found_ty) {
                        if let Some(caret_ident) = extract_caret_line_ident(stderr, &orig_line) {
                            let patched = orig_line.replacen(
                                &caret_ident,
                                &format!("({} as {})", caret_ident, expected_ty),
                                1,
                            );
                            if patched != orig_line {
                                lines[idx] = patched;
                                actions.push(HealAction {
                                    attempt,
                                    rule_id: "mismatched-types-numeric".to_string(),
                                    line: Some(err_line),
                                    description_en: format!("Cast `{}` from `{}` to `{}`", caret_ident, found_ty, expected_ty),
                                    description_tr: format!("`{}` ifadesi `{}` tipinden `{}` tipine dönüştürüldü", caret_ident, found_ty, expected_ty),
                                });
                            }
                        }
                    } else if expected_ty == "&str" && found_ty == "String" {
                        if let Some(caret_ident) = extract_caret_line_ident(stderr, &orig_line) {
                            let patched = orig_line.replacen(
                                &caret_ident,
                                &format!("&{}", caret_ident),
                                1,
                            );
                            if patched != orig_line {
                                lines[idx] = patched;
                                actions.push(HealAction {
                                    attempt,
                                    rule_id: "mismatched-types-borrow".to_string(),
                                    line: Some(err_line),
                                    description_en: format!("Borrowed `{}` as `&str`", caret_ident),
                                    description_tr: format!("`{}` ifadesi `&str` olarak ödünç alındı", caret_ident),
                                });
                            }
                        }
                    } else if expected_ty == "String" && found_ty == "&str" {
                        if let Some(caret_ident) = extract_caret_line_ident(stderr, &orig_line) {
                            let patched = orig_line.replacen(
                                &caret_ident,
                                &format!("{}.to_string()", caret_ident),
                                1,
                            );
                            if patched != orig_line {
                                lines[idx] = patched;
                                actions.push(HealAction {
                                    attempt,
                                    rule_id: "mismatched-types-borrow".to_string(),
                                    line: Some(err_line),
                                    description_en: format!("Converted `{}` from `&str` to `String`", caret_ident),
                                    description_tr: format!("`{}` ifadesi `&str` tipinden `String` tipine çevrildi", caret_ident),
                                });
                            }
                        }
                    } else if expected_ty.starts_with("&[") && found_ty.starts_with("Vec<") {
                        if let Some(caret_ident) = extract_caret_line_ident(stderr, &orig_line) {
                            let patched = orig_line.replacen(
                                &caret_ident,
                                &format!("&{}", caret_ident),
                                1,
                            );
                            if patched != orig_line {
                                lines[idx] = patched;
                                actions.push(HealAction {
                                    attempt,
                                    rule_id: "mismatched-types-borrow".to_string(),
                                    line: Some(err_line),
                                    description_en: format!("Borrowed `{}` as slice `&[...]`", caret_ident),
                                    description_tr: format!("`{}` ifadesi dilim `&[...]` olarak ödünç alındı", caret_ident),
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    let mut out = lines.join("\n");
    if trailing_nl {
        out.push('\n');
    }
    (out, actions)
}

fn heal_cpp_from_stderr(code: &str, stderr: &str, attempt: usize) -> (String, Vec<HealAction>) {
    let mut lines: Vec<String> = code.lines().map(str::to_string).collect();
    let trailing_nl = code.ends_with('\n');
    let mut actions = Vec::new();

    let header_hints = [
        ("runtime_error", "<stdexcept>"),
        ("invalid_argument", "<stdexcept>"),
        ("out_of_range", "<stdexcept>"),
        ("string_view", "<string_view>"),
        ("optional", "<optional>"),
        ("make_unique", "<memory>"),
        ("unique_ptr", "<memory>"),
        ("shared_ptr", "<memory>"),
        ("sort", "<algorithm>"),
        ("accumulate", "<numeric>"),
        ("iota", "<numeric>"),
        ("sqrt", "<cmath>"),
        ("ostringstream", "<sstream>"),
    ];
    for (sym, hdr) in header_hints {
        if (stderr.contains(sym) || stderr.contains("undeclared identifier"))
            && stderr.contains(sym)
            && !code.contains(&format!("#include {}", hdr))
        {
            lines.insert(0, format!("#include {}", hdr));
            actions.push(HealAction {
                attempt,
                rule_id: "missing-cpp-header".to_string(),
                line: Some(1),
                description_en: format!("Added missing `#include {}` for `{}`", hdr, sym),
                description_tr: format!("`{}` için eksik `#include {}` başlığı eklendi", sym, hdr),
            });
            break;
        }
    }

    if actions.is_empty() && stderr.contains("cannot assign to variable") && stderr.contains("with const-qualified type") {
        if let Some(err_line) = extract_cpp_line(stderr) {
            if err_line >= 1 && err_line <= lines.len() {
                for idx in (0..err_line).rev() {
                    let Some((declaration, _)) = lines[idx].split_once('=') else { continue };
                    let Some(name) = declaration.split_whitespace().last() else { continue };
                    if declaration.contains("const ") && stderr.contains(&format!("variable '{}'", name)) {
                        lines[idx] = lines[idx].replacen("const ", "", 1);
                        actions.push(HealAction {
                            attempt,
                            rule_id: "drop-const-local".to_string(),
                            line: Some(idx + 1),
                            description_en: "Removed `const` qualifier from mutated local variable".to_string(),
                            description_tr: "Değiştirilen yerel değişkenden `const` niteleyicisi kaldırıldı".to_string(),
                        });
                        break;
                    }
                }
            }
        }
    }

    let mut out = lines.join("\n");
    if trailing_nl {
        out.push('\n');
    }
    (out, actions)
}

fn extract_backtick_ident_after(text: &str, prefix: &str) -> Option<String> {
    let pos = text.find(prefix)?;
    let rest = &text[pos + prefix.len()..];
    let end = rest.find('`')?;
    let ident = rest[..end].trim();
    if ident.is_empty() {
        None
    } else {
        Some(ident.to_string())
    }
}

fn extract_rustc_line_near(stderr: &str, anchor: &str) -> Option<usize> {
    let anchor_pos = stderr.find(anchor)?;
    let slice = &stderr[anchor_pos..];
    for line in slice.lines().take(6) {
        let trimmed = line.trim_start();
        if let Some(after_arrow) = trimmed.strip_prefix("-->") {
            if let Some(colon_pos) = after_arrow.rfind(':') {
                let before_col = &after_arrow[..colon_pos];
                if let Some(line_colon) = before_col.rfind(':') {
                    if let Ok(n) = before_col[line_colon + 1..].trim().parse::<usize>() {
                        return Some(n);
                    }
                }
            }
        }
    }
    None
}

fn extract_cpp_line(stderr: &str) -> Option<usize> {
    for line in stderr.lines() {
        if line.contains(": error:") {
            let parts: Vec<&str> = line.split(':').collect();
            for p in &parts {
                if let Ok(n) = p.trim().parse::<usize>() {
                    if n > 0 {
                        return Some(n);
                    }
                }
            }
        }
    }
    None
}

fn find_let_decl_above(lines: &[String], from_line: usize, var_name: &str) -> Option<usize> {
    let start = from_line.min(lines.len());
    for idx in (0..start).rev() {
        let t = lines[idx].trim_start();
        if t.starts_with(&format!("let {}:", var_name))
            || t.starts_with(&format!("let {} ", var_name))
            || t.starts_with(&format!("let {}=", var_name))
        {
            return Some(idx + 1);
        }
    }
    None
}

fn find_enclosing_fn_line(lines: &[String], from_line: usize) -> Option<usize> {
    let start = from_line.min(lines.len());
    for idx in (0..start).rev() {
        let t = lines[idx].trim_start();
        if t.starts_with("fn ") || t.starts_with("pub fn ") {
            return Some(idx + 1);
        }
    }
    None
}

fn replace_ident_with_clone(line: &str, ident: &str) -> Option<String> {
    if line.contains(&format!("{}.clone()", ident)) {
        return None;
    }
    let bytes = line.as_bytes();
    let ib = ident.as_bytes();
    let mut i = 0usize;
    while i + ib.len() <= bytes.len() {
        if &bytes[i..i + ib.len()] == ib {
            let left_ok = i == 0 || (!bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_');
            let right_ok = i + ib.len() == bytes.len()
                || (!bytes[i + ib.len()].is_ascii_alphanumeric() && bytes[i + ib.len()] != b'_');
            if left_ok && right_ok {
                let before = &line[..i];
                if !before.trim_end().ends_with("let") && !before.trim_end().ends_with("mut") {
                    let mut out = String::with_capacity(line.len() + 8);
                    out.push_str(&line[..i + ib.len()]);
                    out.push_str(".clone()");
                    out.push_str(&line[i + ib.len()..]);
                    return Some(out);
                }
            }
        }
        i += 1;
    }
    None
}

fn add_explicit_lifetime_to_fn_line(line: &str) -> Option<String> {
    if line.contains("'a") {
        return None;
    }
    let paren = line.find('(')?;
    let fn_pos = line.find("fn ")?;
    if fn_pos >= paren {
        return None;
    }
    let mut out = String::new();
    let header_before_paren = &line[..paren];
    if let Some(lt) = header_before_paren.find('<') {
        out.push_str(&header_before_paren[..=lt]);
        out.push_str("'a, ");
        out.push_str(&header_before_paren[lt + 1..]);
    } else {
        out.push_str(header_before_paren);
        out.push_str("<'a>");
    }
    let rest = &line[paren..];
    let rest_with_lt = rest
        .replace(": &", ": &'a ")
        .replace("-> &", "-> &'a ");
    out.push_str(&rest_with_lt);
    Some(out)
}

fn extract_expected_found_types(stderr: &str) -> Option<(String, String)> {
    let exp_pos = stderr.find("expected `")?;
    let exp_rest = &stderr[exp_pos + 10..];
    let exp_end = exp_rest.find('`')?;
    let expected = exp_rest[..exp_end].to_string();

    let fnd_pos = exp_rest.find("found `")?;
    let fnd_rest = &exp_rest[fnd_pos + 7..];
    let fnd_end = fnd_rest.find('`')?;
    let found = fnd_rest[..fnd_end].to_string();
    Some((expected, found))
}

fn is_rust_numeric(ty: &str) -> bool {
    matches!(
        ty,
        "i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize" | "f32" | "f64"
    )
}

fn extract_caret_line_ident(stderr: &str, code_line: &str) -> Option<String> {
    for line in stderr.lines() {
        if let Some(pipe_pos) = line.find('|') {
            let rhs = &line[pipe_pos + 1..];
            if rhs.contains('^') {
                let offset = rhs.find('^').unwrap_or(0);
                let col = offset.saturating_sub(1);
                if col < code_line.len() {
                    let bytes = code_line.as_bytes();
                    let mut s = col;
                    while s > 0 && (bytes[s - 1].is_ascii_alphanumeric() || bytes[s - 1] == b'_') {
                        s -= 1;
                    }
                    let mut e = col;
                    while e < bytes.len() && (bytes[e].is_ascii_alphanumeric() || bytes[e] == b'_') {
                        e += 1;
                    }
                    if e > s {
                        return Some(code_line[s..e].to_string());
                    }
                }
            }
        }
    }
    // Fallback: look for last simple identifier before `;` or `,`
    let trimmed = code_line.trim().trim_end_matches(';');
    if let Some((_, rhs)) = trimmed.rsplit_once('=') {
        let tok = rhs.trim();
        if tok.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !tok.is_empty() {
            return Some(tok.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repairs_are_local_and_reported_in_both_languages() {
        use Language::{Cpp, Rust};
        let cases = [
            (Rust, "let x = 1;\nx += 1;", "cannot assign twice to immutable variable `x`\n--> main.rs:2:1",
             "missing-mut", "let mut x = 1;\nx += 1;"),
            (Rust, "fn push(xs: &Vec<i32>) {\nxs.push(1);\n}",
             "cannot borrow `*xs` as mutable, as it is behind a `&` reference\n--> main.rs:2:1",
             "mut-ref-param", "fn push(xs: &mut Vec<i32>) {\nxs.push(1);\n}"),
            (Rust, "take(value);\nread(value);",
             "use of moved value: `value`\n--> main.rs:2:6\n1 | take(value);\n  |      ^^^^^ value moved here",
             "use-of-moved-value", "take(value.clone());\nread(value);"),
            (Rust, "fn pick(x: &mut i32, y: &i32) -> &i32 { x }",
             "missing lifetime specifier\n--> main.rs:1:32",
             "missing-lifetime", "fn pick<'a>(x: &'a mut i32, y: &'a i32) -> &'a i32 { x }"),
            (Rust, "let n: i64 = value;", "mismatched types\n--> main.rs:1:14\nexpected `i64`, found `i32`",
             "mismatched-types-numeric", "let n: i64 = (value as i64);"),
            (Rust, "let s: &str = value;", "mismatched types\n--> main.rs:1:15\nexpected `&str`, found `String`",
             "mismatched-types-borrow", "let s: &str = &value;"),
            (Cpp, "std::optional<int> x;", "no template named 'optional' in namespace 'std'",
             "missing-cpp-header", "#include <optional>\nstd::optional<int> x;"),
            (Cpp, "const int x = 1;\nconst int y = 2;\nx = y;",
             "main.cpp:3:1: error: cannot assign to variable 'x' with const-qualified type",
             "drop-const-local", "int x = 1;\nconst int y = 2;\nx = y;"),
        ];
        for (lang, source, diagnostic, rule, expected) in cases {
            let (fixed, actions) = apply_deterministic_heal_pass(source, lang, diagnostic, 1);
            assert_eq!(fixed, expected, "{}", rule);
            assert_eq!(actions.len(), 1);
            assert_eq!(actions[0].rule_id, rule);
            assert!(actions[0].line.is_some());
            assert!(!actions[0].description_en.is_empty() && !actions[0].description_tr.is_empty());
        }
    }
}

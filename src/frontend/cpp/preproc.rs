use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub(crate) struct MacroDef {
    pub params: Option<Vec<String>>,
    pub body: String,
}

#[derive(Debug, Clone, Default)]
pub struct FileDirectives {
    pub includes: Vec<String>,
    pub header_guard: Option<String>,
    pub pragma_once: bool,
}

/// Scans local `#include "..."`, `#pragma once`, and `#ifndef GUARD` header guards.
pub fn scan_directives(source: &str) -> FileDirectives {
    let mut dirs = FileDirectives::default();
    let mut pending_ifndef: Option<String> = None;

    for line in source.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix('#') else {
            continue;
        };
        let dir = rest.trim_start();
        if dir.starts_with("pragma") && dir[6..].trim() == "once" {
            dirs.pragma_once = true;
            continue;
        }
        if let Some(after_inc) = dir.strip_prefix("include") {
            let inc = after_inc.trim_start();
            if let Some(quoted) = inc.strip_prefix('"') {
                if let Some(end) = quoted.find('"') {
                    dirs.includes.push(quoted[..end].to_string());
                }
            }
            continue;
        }
        if dirs.header_guard.is_none() {
            if let Some(after_ifndef) = dir.strip_prefix("ifndef") {
                if after_ifndef.starts_with(char::is_whitespace) {
                    if let Some(sym) = after_ifndef.split_whitespace().next() {
                        pending_ifndef = Some(sym.to_string());
                        continue;
                    }
                }
            }
            if let Some(ref guard) = pending_ifndef {
                if let Some(after_def) = dir.strip_prefix("define") {
                    if after_def.starts_with(char::is_whitespace) {
                        if let Some(sym) = after_def.split_whitespace().next() {
                            if sym == guard {
                                dirs.header_guard = Some(guard.clone());
                            }
                        }
                    }
                }
                pending_ifndef = None;
            }
        }
    }
    dirs
}

/// Collects `#define` / `#undef` macros from a header or source file into `macros`.
pub(crate) fn collect_macros(source: &str, macros: &mut HashMap<String, MacroDef>) {
    let joined = join_continuations(source);
    for line in joined.lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix('#') {
            let dir = rest.trim_start();
            if let Some(after_def) = dir.strip_prefix("define") {
                if after_def.starts_with(char::is_whitespace) {
                    parse_define(after_def.trim_start(), macros);
                }
            } else if let Some(after_undef) = dir.strip_prefix("undef") {
                if after_undef.starts_with(char::is_whitespace) {
                    let name = after_undef.trim().split_whitespace().next().unwrap_or("");
                    macros.remove(name);
                }
            }
        }
    }
}

/// Lightweight C++ preprocessor supporting line continuations (`\`),
/// object-like & function-like `#define`, `#undef`, `#ifdef`/`#ifndef`/`#else`/`#endif`,
/// `#param` stringification, `##` token pasting, and recursive X-Macro expansion.
pub fn preprocess(source: &str) -> String {
    let macros = HashMap::new();
    preprocess_with_macros(source, &macros)
}

pub(crate) fn preprocess_with_macros(
    source: &str,
    initial_macros: &HashMap<String, MacroDef>,
) -> String {
    let empty_defs = BTreeMap::new();
    preprocess_with_build_context(source, initial_macros, &empty_defs, &[], false)
}

pub(crate) fn preprocess_with_build_context(
    source: &str,
    initial_macros: &HashMap<String, MacroDef>,
    defines: &BTreeMap<String, Option<String>>,
    include_dirs: &[PathBuf],
    inline_headers: bool,
) -> String {
    let mut macros: HashMap<String, MacroDef> = initial_macros.clone();
    for (k, v) in defines {
        macros.insert(
            k.clone(),
            MacroDef {
                params: None,
                body: v.clone().unwrap_or_else(|| "1".to_string()),
            },
        );
    }
    let mut visited_headers = HashSet::new();
    preprocess_inner(source, &mut macros, include_dirs, inline_headers, &mut visited_headers)
}

fn preprocess_inner(
    source: &str,
    macros: &mut HashMap<String, MacroDef>,
    include_dirs: &[PathBuf],
    inline_headers: bool,
    visited_headers: &mut HashSet<PathBuf>,
) -> String {
    // 1. Join backslash-newline line continuations
    let joined = join_continuations(source);
    let mut out = String::with_capacity(joined.len());
    // Stack of (parent_active, branch_taken, current_active)
    let mut cond_stack: Vec<(bool, bool, bool)> = Vec::new();
    let mut seen_non_comment_code = false;

    for line in joined.lines() {
        let trimmed = line.trim_start();
        let active = cond_stack.last().map(|c| c.2).unwrap_or(true);

        if let Some(rest) = trimmed.strip_prefix('#') {
            let dir = rest.trim_start();
            if let Some(after_ifndef) = dir.strip_prefix("ifndef") {
                if after_ifndef.starts_with(char::is_whitespace) {
                    let sym = after_ifndef.split_whitespace().next().unwrap_or("");
                    let is_top_guard = !seen_non_comment_code
                        && macros.get(sym).map_or(true, |m| m.body.is_empty());
                    let cond = active && (!macros.contains_key(sym) || is_top_guard);
                    cond_stack.push((active, cond, cond));
                    seen_non_comment_code = true;
                    continue;
                }
            }
            if let Some(after_ifdef) = dir.strip_prefix("ifdef") {
                if after_ifdef.starts_with(char::is_whitespace) {
                    let sym = after_ifdef.split_whitespace().next().unwrap_or("");
                    let cond = active && macros.contains_key(sym);
                    cond_stack.push((active, cond, cond));
                    continue;
                }
            }
            if let Some(after_if) = dir.strip_prefix("if") {
                if after_if.starts_with(char::is_whitespace) || after_if.starts_with('(') || after_if.starts_with('!') {
                    let cond = active && eval_if_expr(after_if.trim(), macros);
                    cond_stack.push((active, cond, cond));
                    continue;
                }
            }
            if let Some(after_elif) = dir.strip_prefix("elif") {
                if after_elif.starts_with(char::is_whitespace) || after_elif.starts_with('(') || after_elif.starts_with('!') {
                    if let Some((parent_act, taken, cur_act)) = cond_stack.last_mut() {
                        if *parent_act && !*taken {
                            let cond = eval_if_expr(after_elif.trim(), macros);
                            *taken = cond;
                            *cur_act = cond;
                        } else {
                            *cur_act = false;
                        }
                    }
                    continue;
                }
            }
            if dir == "else" || dir.starts_with("else ") || dir.starts_with("else\t") {
                if let Some((parent_act, taken, cur_act)) = cond_stack.last_mut() {
                    *cur_act = *parent_act && !*taken;
                    *taken = true;
                }
                continue;
            }
            if dir == "endif" || dir.starts_with("endif ") || dir.starts_with("endif\t") || dir.starts_with("endif/") {
                cond_stack.pop();
                continue;
            }
            if !active {
                continue;
            }
            if let Some(after_def) = dir.strip_prefix("define") {
                if after_def.starts_with(char::is_whitespace) {
                    parse_define(after_def.trim_start(), macros);
                }
                continue;
            }
            if let Some(after_undef) = dir.strip_prefix("undef") {
                if after_undef.starts_with(char::is_whitespace) {
                    let name = after_undef.trim().split_whitespace().next().unwrap_or("");
                    macros.remove(name);
                }
                continue;
            }
            if let Some(after_inc) = dir.strip_prefix("include") {
                if !include_dirs.is_empty() {
                    let inc_trimmed = after_inc.trim();
                    let header_rel = if let Some(q) = inc_trimmed.strip_prefix('"') {
                        q.split('"').next()
                    } else if let Some(a) = inc_trimmed.strip_prefix('<') {
                        a.split('>').next()
                    } else {
                        None
                    };
                    if let Some(rel) = header_rel {
                        if let Some(found) = resolve_include_in_dirs(rel, include_dirs) {
                            if visited_headers.insert(found.clone()) {
                                if let Ok(hsrc) = fs::read_to_string(&found) {
                                    let expanded_h = preprocess_inner(
                                        &hsrc,
                                        macros,
                                        include_dirs,
                                        inline_headers,
                                        visited_headers,
                                    );
                                    if inline_headers {
                                        out.push_str(&expanded_h);
                                        out.push('\n');
                                    }
                                }
                            }
                        }
                    }
                }
                continue;
            }
            // Strip #pragma, etc.
            continue;
        }

        if !active {
            continue;
        }
        if !trimmed.is_empty() && !trimmed.starts_with("//") && !trimmed.starts_with("/*") {
            seen_non_comment_code = true;
        }

        let expanded = expand_line(line, macros, 0);
        out.push_str(&expanded);
        out.push('\n');
    }

    out
}

fn resolve_include_in_dirs(rel: &str, include_dirs: &[PathBuf]) -> Option<PathBuf> {
    let rel_path = Path::new(rel);
    if rel_path.is_absolute() && rel_path.is_file() {
        return Some(rel_path.to_path_buf());
    }
    for dir in include_dirs {
        let cand = dir.join(rel_path);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn eval_if_expr(expr: &str, macros: &HashMap<String, MacroDef>) -> bool {
    let s = expr.trim();
    if s.is_empty() {
        return false;
    }
    // Split on top-level ||
    if let Some((l, r)) = split_top_level_op(s, "||") {
        return eval_if_expr(l, macros) || eval_if_expr(r, macros);
    }
    // Split on top-level &&
    if let Some((l, r)) = split_top_level_op(s, "&&") {
        return eval_if_expr(l, macros) && eval_if_expr(r, macros);
    }
    let s = strip_outer_parens(s);
    if let Some(rest) = s.strip_prefix('!') {
        return !eval_if_expr(rest, macros);
    }
    if let Some(inner) = s.strip_prefix("defined") {
        let sym = inner.trim().trim_start_matches('(').trim_end_matches(')').trim();
        return macros.contains_key(sym);
    }
    for (op, cmp_fn) in [
        ("==", (|a: i64, b: i64| a == b) as fn(i64, i64) -> bool),
        ("!=", |a, b| a != b),
        (">=", |a, b| a >= b),
        ("<=", |a, b| a <= b),
        (">", |a, b| a > b),
        ("<", |a, b| a < b),
    ] {
        if let Some((l, r)) = split_top_level_op(s, op) {
            let lv = eval_if_int(l, macros);
            let rv = eval_if_int(r, macros);
            return cmp_fn(lv, rv);
        }
    }
    eval_if_int(s, macros) != 0
}

fn eval_if_int(tok: &str, macros: &HashMap<String, MacroDef>) -> i64 {
    let t = tok.trim();
    if let Ok(n) = t.parse::<i64>() {
        return n;
    }
    if let Some(def) = macros.get(t) {
        if let Ok(n) = def.body.trim().parse::<i64>() {
            return n;
        }
        return if def.body.trim().is_empty() { 1 } else { 1 };
    }
    0
}

fn strip_outer_parens(s: &str) -> &str {
    let mut cur = s.trim();
    while cur.starts_with('(') && cur.ends_with(')') {
        let inner = &cur[1..cur.len() - 1];
        let mut depth = 0i32;
        let mut balanced = true;
        for ch in inner.chars() {
            if ch == '(' {
                depth += 1;
            } else if ch == ')' {
                depth -= 1;
                if depth < 0 {
                    balanced = false;
                    break;
                }
            }
        }
        if balanced && depth == 0 {
            cur = inner.trim();
        } else {
            break;
        }
    }
    cur
}

fn split_top_level_op<'a>(s: &'a str, op: &str) -> Option<(&'a str, &'a str)> {
    let bytes = s.as_bytes();
    let op_bytes = op.as_bytes();
    let mut depth = 0usize;
    let mut i = 0usize;
    while i + op_bytes.len() <= bytes.len() {
        match bytes[i] {
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            _ if depth == 0 && &bytes[i..i + op_bytes.len()] == op_bytes => {
                return Some((&s[..i], &s[i + op_bytes.len()..]));
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn join_continuations(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let chars: Vec<char> = source.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' {
            if i + 1 < chars.len() && chars[i + 1] == '\n' {
                i += 2;
                continue;
            }
            if i + 2 < chars.len() && chars[i + 1] == '\r' && chars[i + 2] == '\n' {
                i += 3;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn parse_define(rest: &str, macros: &mut HashMap<String, MacroDef>) {
    let bytes = rest.as_bytes();
    let mut i = 0;
    while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
        i += 1;
    }
    if i == 0 {
        return;
    }
    let name = rest[..i].to_string();
    // Function-like macro: '(' immediately follows name with NO space
    if i < bytes.len() && bytes[i] == b'(' {
        i += 1;
        let param_start = i;
        while i < bytes.len() && bytes[i] != b')' {
            i += 1;
        }
        let params: Vec<String> = rest[param_start..i]
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if i < bytes.len() && bytes[i] == b')' {
            i += 1;
        }
        let body = rest[i..].trim().to_string();
        macros.insert(
            name,
            MacroDef {
                params: Some(params),
                body,
            },
        );
    } else {
        let body = rest[i..].trim().to_string();
        macros.insert(name, MacroDef { params: None, body });
    }
}

fn expand_line(input: &str, macros: &HashMap<String, MacroDef>, depth: usize) -> String {
    if depth > 16 || macros.is_empty() {
        return input.to_string();
    }
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut out = String::with_capacity(len);
    let mut changed = false;

    while i < len {
        // Preserve string literals
        if bytes[i] == b'"' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push_str(&input[start..i]);
            continue;
        }
        // Preserve char literals
        if bytes[i] == b'\'' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'\'' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push_str(&input[start..i]);
            continue;
        }
        // Preserve line comments
        if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            out.push_str(&input[i..]);
            break;
        }

        // Identifier
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let ident = &input[start..i];
            if let Some(def) = macros.get(ident) {
                match &def.params {
                    None => {
                        out.push_str(&def.body);
                        changed = true;
                        continue;
                    }
                    Some(params) => {
                        // Look for '(' skipping optional whitespace
                        let mut j = i;
                        while j < len && bytes[j].is_ascii_whitespace() {
                            j += 1;
                        }
                        if j < len && bytes[j] == b'(' {
                            if let Some((args, after_paren)) = parse_macro_args(input, j) {
                                let subst = substitute_macro(&def.body, params, &args);
                                out.push_str(&subst);
                                i = after_paren;
                                changed = true;
                                continue;
                            }
                        }
                    }
                }
            }
            out.push_str(ident);
            continue;
        }

        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    if changed {
        expand_line(&out, macros, depth + 1)
    } else {
        out
    }
}

fn parse_macro_args(input: &str, open_paren: usize) -> Option<(Vec<String>, usize)> {
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut i = open_paren + 1;
    let mut depth = 1usize;
    let mut args = Vec::new();
    let mut cur = String::new();

    while i < len && depth > 0 {
        let b = bytes[i];
        if b == b'(' {
            depth += 1;
            cur.push('(');
            i += 1;
        } else if b == b')' {
            depth -= 1;
            if depth == 0 {
                args.push(cur.trim().to_string());
                i += 1;
                return Some((args, i));
            }
            cur.push(')');
            i += 1;
        } else if b == b',' && depth == 1 {
            args.push(cur.trim().to_string());
            cur.clear();
            i += 1;
        } else {
            let ch = input[i..].chars().next().unwrap();
            cur.push(ch);
            i += ch.len_utf8();
        }
    }
    None
}

fn substitute_macro(body: &str, params: &[String], args: &[String]) -> String {
    let mut param_map: HashMap<&str, &str> = HashMap::new();
    for (p, a) in params.iter().zip(args.iter()) {
        param_map.insert(p.as_str(), a.as_str());
    }

    let bytes = body.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut out = String::with_capacity(len * 2);

    while i < len {
        // Token pasting operator `##`: strip surrounding whitespace and glue
        if bytes[i] == b'#' && i + 1 < len && bytes[i + 1] == b'#' {
            while out.ends_with(' ') || out.ends_with('\t') {
                out.pop();
            }
            i += 2;
            while i < len && (bytes[i] == b' ' || bytes[i] == b'\t') {
                i += 1;
            }
            continue;
        }

        // Stringification `#param`
        if bytes[i] == b'#' {
            let mut j = i + 1;
            while j < len && (bytes[j] == b' ' || bytes[j] == b'\t') {
                j += 1;
            }
            let start = j;
            while j < len && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            let pname = &body[start..j];
            if let Some(arg) = param_map.get(pname) {
                out.push('"');
                out.push_str(&arg.replace('\\', "\\\\").replace('"', "\\\""));
                out.push('"');
                i = j;
                continue;
            }
        }

        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let ident = &body[start..i];
            if let Some(arg) = param_map.get(ident) {
                out.push_str(arg);
            } else {
                out.push_str(ident);
            }
            continue;
        }

        let ch = body[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

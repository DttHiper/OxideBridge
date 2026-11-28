use std::collections::HashMap;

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
    // 1. Join backslash-newline line continuations
    let joined = join_continuations(source);
    let mut macros: HashMap<String, MacroDef> = initial_macros.clone();
    let mut out = String::with_capacity(joined.len());
    let mut cond_stack: Vec<bool> = Vec::new();
    let mut seen_non_comment_code = false;

    for line in joined.lines() {
        let trimmed = line.trim_start();
        let active = cond_stack.iter().all(|&b| b);

        if let Some(rest) = trimmed.strip_prefix('#') {
            let dir = rest.trim_start();
            if let Some(after_ifndef) = dir.strip_prefix("ifndef") {
                if after_ifndef.starts_with(char::is_whitespace) {
                    let sym = after_ifndef.split_whitespace().next().unwrap_or("");
                    // If this looks like a top-of-file header guard, treat as active
                    // so the guarded file content is parsed cleanly.
                    let cond = !macros.contains_key(sym) || !seen_non_comment_code;
                    cond_stack.push(cond);
                    continue;
                }
            }
            if let Some(after_ifdef) = dir.strip_prefix("ifdef") {
                if after_ifdef.starts_with(char::is_whitespace) {
                    let sym = after_ifdef.split_whitespace().next().unwrap_or("");
                    cond_stack.push(macros.contains_key(sym));
                    continue;
                }
            }
            if dir == "else" || dir.starts_with("else ") || dir.starts_with("else\t") {
                if let Some(last) = cond_stack.last_mut() {
                    *last = !*last;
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
                    parse_define(after_def.trim_start(), &mut macros);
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
            // Strip #include, #pragma, etc.
            continue;
        }

        if !active {
            continue;
        }
        if !trimmed.is_empty() && !trimmed.starts_with("//") && !trimmed.starts_with("/*") {
            seen_non_comment_code = true;
        }

        let expanded = expand_line(line, &macros, 0);
        out.push_str(&expanded);
        out.push('\n');
    }

    out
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

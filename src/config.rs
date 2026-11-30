use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NamingStyle {
    #[default]
    Preserve,
    Idiomatic,
}

impl NamingStyle {
    pub fn from_str_name(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "preserve" | "keep" | "original" => Some(Self::Preserve),
            "idiomatic" | "auto" | "convert" => Some(Self::Idiomatic),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Preserve => "preserve",
            Self::Idiomatic => "idiomatic",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectConfig {
    pub cpp_std: String,
    pub strict_safe_rust: bool,
    pub naming_style: NamingStyle,
    pub ignore_dirs: Vec<String>,
    pub type_mappings: BTreeMap<String, String>,
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            cpp_std: "c++20".to_string(),
            strict_safe_rust: false,
            naming_style: NamingStyle::Preserve,
            ignore_dirs: vec![
                "build".to_string(),
                "target".to_string(),
                ".git".to_string(),
                "node_modules".to_string(),
            ],
            type_mappings: BTreeMap::new(),
        }
    }
}

/// Parses a zero-dependency subset of TOML for `oxidebridge.toml`.
pub fn parse_toml_config(src: &str) -> Result<ProjectConfig, String> {
    let mut cfg = ProjectConfig::default();
    let mut section = String::new();
    let mut pending_key: Option<String> = None;
    let mut pending_val = String::new();
    let mut bracket_depth: i32 = 0;

    for (idx, raw_line) in src.lines().enumerate() {
        let line_no = idx + 1;
        let stripped = strip_toml_comment(raw_line);
        let trimmed = stripped.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some(ref key) = pending_key {
            pending_val.push(' ');
            pending_val.push_str(trimmed);
            bracket_depth += count_bracket_delta(trimmed);
            if bracket_depth <= 0 {
                let k = key.clone();
                let v = pending_val.trim().to_string();
                pending_key = None;
                pending_val.clear();
                bracket_depth = 0;
                apply_toml_kv(&mut cfg, &section, &k, &v, line_no)?;
            }
            continue;
        }

        if trimmed.starts_with('[') && trimmed.ends_with(']') && !trimmed.starts_with("[[") {
            section = trimmed[1..trimmed.len() - 1].trim().to_string();
            continue;
        }

        let Some((raw_k, raw_v)) = split_kv(trimmed) else {
            return Err(format!("line {}: expected key = value", line_no));
        };
        let key = unquote_key(raw_k.trim());
        let val = raw_v.trim();
        let delta = count_bracket_delta(val);
        if val.starts_with('[') && delta > 0 {
            pending_key = Some(key);
            pending_val = val.to_string();
            bracket_depth = delta;
        } else {
            apply_toml_kv(&mut cfg, &section, &key, val, line_no)?;
        }
    }

    if pending_key.is_some() {
        return Err("Unterminated array in oxidebridge.toml".to_string());
    }

    Ok(cfg)
}

fn strip_toml_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_dq = false;
    let mut in_sq = false;
    let mut escaped = false;
    for (i, &b) in bytes.iter().enumerate() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_dq {
            if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_dq = false;
            }
            continue;
        }
        if in_sq {
            if b == b'\'' {
                in_sq = false;
            }
            continue;
        }
        match b {
            b'"' => in_dq = true,
            b'\'' => in_sq = true,
            b'#' => return &line[..i],
            _ => {}
        }
    }
    line
}

fn split_kv(line: &str) -> Option<(&str, &str)> {
    let bytes = line.as_bytes();
    let mut in_dq = false;
    let mut in_sq = false;
    let mut escaped = false;
    for (i, &b) in bytes.iter().enumerate() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_dq {
            if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_dq = false;
            }
            continue;
        }
        if in_sq {
            if b == b'\'' {
                in_sq = false;
            }
            continue;
        }
        match b {
            b'"' => in_dq = true,
            b'\'' => in_sq = true,
            b'=' => return Some((&line[..i], &line[i + 1..])),
            _ => {}
        }
    }
    None
}

fn count_bracket_delta(s: &str) -> i32 {
    let bytes = s.as_bytes();
    let mut in_dq = false;
    let mut in_sq = false;
    let mut escaped = false;
    let mut delta = 0i32;
    for &b in bytes {
        if escaped {
            escaped = false;
            continue;
        }
        if in_dq {
            if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_dq = false;
            }
            continue;
        }
        if in_sq {
            if b == b'\'' {
                in_sq = false;
            }
            continue;
        }
        match b {
            b'"' => in_dq = true,
            b'\'' => in_sq = true,
            b'[' => delta += 1,
            b']' => delta -= 1,
            _ => {}
        }
    }
    delta
}

fn unquote_key(k: &str) -> String {
    if (k.starts_with('"') && k.ends_with('"') && k.len() >= 2)
        || (k.starts_with('\'') && k.ends_with('\'') && k.len() >= 2)
    {
        k[1..k.len() - 1].to_string()
    } else {
        k.to_string()
    }
}

fn parse_toml_string(val: &str, line_no: usize) -> Result<String, String> {
    let v = val.trim();
    if v.starts_with('"') && v.ends_with('"') && v.len() >= 2 {
        let inner = &v[1..v.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                match chars.next() {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => return Err(format!("line {}: trailing backslash in string", line_no)),
                }
            } else {
                out.push(ch);
            }
        }
        Ok(out)
    } else if v.starts_with('\'') && v.ends_with('\'') && v.len() >= 2 {
        Ok(v[1..v.len() - 1].to_string())
    } else {
        Err(format!("line {}: expected string literal, got '{}'", line_no, v))
    }
}

fn parse_toml_bool(val: &str, line_no: usize) -> Result<bool, String> {
    match val.trim() {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(format!("line {}: expected boolean, got '{}'", line_no, other)),
    }
}

fn parse_toml_string_array(val: &str, line_no: usize) -> Result<Vec<String>, String> {
    let v = val.trim();
    if !v.starts_with('[') || !v.ends_with(']') {
        return Err(format!("line {}: expected array [...]", line_no));
    }
    let inner = v[1..v.len() - 1].trim();
    if inner.is_empty() {
        return Ok(Vec::new());
    }
    let mut items = Vec::new();
    let mut cur = String::new();
    let mut in_dq = false;
    let mut in_sq = false;
    let mut escaped = false;
    for ch in inner.chars() {
        if escaped {
            cur.push(ch);
            escaped = false;
            continue;
        }
        if in_dq {
            if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_dq = false;
            }
            cur.push(ch);
            continue;
        }
        if in_sq {
            if ch == '\'' {
                in_sq = false;
            }
            cur.push(ch);
            continue;
        }
        match ch {
            '"' => {
                in_dq = true;
                cur.push(ch);
            }
            '\'' => {
                in_sq = true;
                cur.push(ch);
            }
            ',' => {
                let s = cur.trim();
                if !s.is_empty() {
                    items.push(parse_toml_string(s, line_no)?);
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    let tail = cur.trim();
    if !tail.is_empty() {
        items.push(parse_toml_string(tail, line_no)?);
    }
    Ok(items)
}

fn apply_toml_kv(
    cfg: &mut ProjectConfig,
    section: &str,
    key: &str,
    val: &str,
    line_no: usize,
) -> Result<(), String> {
    if section == "type_mappings" {
        let mapped = parse_toml_string(val, line_no)?;
        cfg.type_mappings.insert(key.to_string(), mapped);
        return Ok(());
    }
    if !section.is_empty() && section != "oxidebridge" {
        return Ok(());
    }
    match key {
        "cpp_std" => {
            let s = parse_toml_string(val, line_no)?.to_ascii_lowercase();
            cfg.cpp_std = match s.as_str() {
                "c++17" | "17" => "c++17".to_string(),
                "c++23" | "23" => "c++23".to_string(),
                _ => "c++20".to_string(),
            };
        }
        "strict_safe_rust" => {
            cfg.strict_safe_rust = parse_toml_bool(val, line_no)?;
        }
        "naming_style" => {
            let s = parse_toml_string(val, line_no)?;
            cfg.naming_style = NamingStyle::from_str_name(&s)
                .ok_or_else(|| format!("line {}: invalid naming_style '{}'", line_no, s))?;
        }
        "ignore_dirs" => {
            cfg.ignore_dirs = parse_toml_string_array(val, line_no)?;
        }
        _ => {}
    }
    Ok(())
}

pub fn load_config_file(path: &Path) -> Result<ProjectConfig, String> {
    let text = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;
    parse_toml_config(&text)
}

/// Searches `start` (or its parent directory) and then current working directory for `oxidebridge.toml`.
pub fn discover_config(start: Option<&Path>) -> (ProjectConfig, Option<PathBuf>) {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(p) = start {
        if p.is_dir() {
            candidates.push(p.join("oxidebridge.toml"));
        } else if let Some(parent) = p.parent() {
            if !parent.as_os_str().is_empty() {
                candidates.push(parent.join("oxidebridge.toml"));
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        let c = cwd.join("oxidebridge.toml");
        if !candidates.contains(&c) {
            candidates.push(c);
        }
    }
    for cand in candidates {
        if cand.is_file() {
            if let Ok(cfg) = load_config_file(&cand) {
                return (cfg, Some(cand));
            }
        }
    }
    (ProjectConfig::default(), None)
}

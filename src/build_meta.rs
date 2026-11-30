use crate::json::{parse_json, JsonValue};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BuildContext {
    pub defines: BTreeMap<String, Option<String>>,
    pub include_dirs: Vec<PathBuf>,
    pub file_defines: HashMap<String, BTreeMap<String, Option<String>>>,
    pub file_includes: HashMap<String, Vec<PathBuf>>,
    pub detected_files: Vec<String>,
}

impl BuildContext {
    pub fn is_empty(&self) -> bool {
        self.defines.is_empty() && self.include_dirs.is_empty()
    }

    pub fn merge(&mut self, other: BuildContext) {
        for (k, v) in other.defines {
            self.defines.insert(k, v);
        }
        for dir in other.include_dirs {
            if !self.include_dirs.contains(&dir) {
                self.include_dirs.push(dir);
            }
        }
        for (file, defs) in other.file_defines {
            let entry = self.file_defines.entry(file).or_default();
            for (k, v) in defs {
                entry.insert(k, v);
            }
        }
        for (file, incs) in other.file_includes {
            let entry = self.file_includes.entry(file).or_default();
            for inc in incs {
                if !entry.contains(&inc) {
                    entry.push(inc);
                }
            }
        }
        for df in other.detected_files {
            if !self.detected_files.contains(&df) {
                self.detected_files.push(df);
            }
        }
    }

    pub fn defines_for_file(&self, path: &Path) -> BTreeMap<String, Option<String>> {
        let mut out = self.defines.clone();
        let norm = path.to_string_lossy().replace('\\', "/");
        if let Some(defs) = self.file_defines.get(&norm) {
            for (k, v) in defs {
                out.insert(k.clone(), v.clone());
            }
        } else if let Some(fname) = path.file_name().and_then(|s| s.to_str()) {
            if let Some(defs) = self.file_defines.get(fname) {
                for (k, v) in defs {
                    out.insert(k.clone(), v.clone());
                }
            }
        }
        out
    }

    pub fn includes_for_file(&self, path: &Path) -> Vec<PathBuf> {
        let mut out = self.include_dirs.clone();
        let norm = path.to_string_lossy().replace('\\', "/");
        let extra = self.file_includes.get(&norm).or_else(|| {
            path.file_name()
                .and_then(|s| s.to_str())
                .and_then(|f| self.file_includes.get(f))
        });
        if let Some(incs) = extra {
            for inc in incs {
                if !out.contains(inc) {
                    out.push(inc.clone());
                }
            }
        }
        out
    }
}

/// Parses a `compile_commands.json` file into a `BuildContext`, extracting `-D` and `-I` flags.
pub fn parse_compile_commands(json_str: &str, base_dir: &Path) -> Result<BuildContext, String> {
    let val = parse_json(json_str)?;
    let JsonValue::Array(entries) = val else {
        return Err("compile_commands.json must be a JSON array".to_string());
    };
    let mut ctx = BuildContext::default();

    for entry in entries {
        let dir = entry
            .get_str("directory")
            .map(|d| resolve_dir(base_dir, d))
            .unwrap_or_else(|| base_dir.to_path_buf());
        let file = entry.get_str("file").unwrap_or("").to_string();

        let args: Vec<String> = if let Some(arr) = entry.get_array("arguments") {
            arr.iter()
                .filter_map(|v| match v {
                    JsonValue::Str(s) => Some(s.clone()),
                    _ => None,
                })
                .collect()
        } else if let Some(cmd) = entry.get_str("command") {
            split_shell_args(cmd)
        } else {
            Vec::new()
        };

        let mut f_defs: BTreeMap<String, Option<String>> = BTreeMap::new();
        let mut f_incs: Vec<PathBuf> = Vec::new();
        let mut i = 0usize;
        while i < args.len() {
            let arg = &args[i];
            if arg == "-D" {
                if let Some(def) = args.get(i + 1) {
                    insert_define(&mut ctx.defines, def);
                    insert_define(&mut f_defs, def);
                    i += 2;
                    continue;
                }
            } else if let Some(def) = arg.strip_prefix("-D") {
                if !def.is_empty() {
                    insert_define(&mut ctx.defines, def);
                    insert_define(&mut f_defs, def);
                }
            } else if arg == "-I" || arg == "-isystem" || arg == "-iquote" {
                if let Some(inc) = args.get(i + 1) {
                    let resolved = resolve_dir(&dir, inc);
                    push_unique_dir(&mut ctx.include_dirs, resolved.clone());
                    push_unique_dir(&mut f_incs, resolved);
                    i += 2;
                    continue;
                }
            } else if let Some(inc) = arg.strip_prefix("-I") {
                if !inc.is_empty() {
                    let resolved = resolve_dir(&dir, inc);
                    push_unique_dir(&mut ctx.include_dirs, resolved.clone());
                    push_unique_dir(&mut f_incs, resolved);
                }
            } else if let Some(inc) = arg.strip_prefix("-isystem") {
                if !inc.is_empty() {
                    let resolved = resolve_dir(&dir, inc);
                    push_unique_dir(&mut ctx.include_dirs, resolved.clone());
                    push_unique_dir(&mut f_incs, resolved);
                }
            }
            i += 1;
        }

        if !file.is_empty() {
            let norm = file.replace('\\', "/");
            if !f_defs.is_empty() {
                ctx.file_defines.insert(norm.clone(), f_defs.clone());
                if let Some(fname) = Path::new(&norm).file_name().and_then(|s| s.to_str()) {
                    ctx.file_defines.entry(fname.to_string()).or_insert(f_defs);
                }
            }
            if !f_incs.is_empty() {
                ctx.file_includes.insert(norm.clone(), f_incs.clone());
                if let Some(fname) = Path::new(&norm).file_name().and_then(|s| s.to_str()) {
                    ctx.file_includes.entry(fname.to_string()).or_insert(f_incs);
                }
            }
        }
    }

    Ok(ctx)
}

/// Parses `CMakeLists.txt` using a pure-`std` command scanner for include directories and compile definitions.
pub fn parse_cmake_lists(cmake_str: &str, base_dir: &Path) -> BuildContext {
    let mut ctx = BuildContext::default();
    let mut vars: HashMap<String, String> = HashMap::new();
    let base_str = base_dir.to_string_lossy().to_string();
    vars.insert("CMAKE_CURRENT_SOURCE_DIR".to_string(), base_str.clone());
    vars.insert("CMAKE_SOURCE_DIR".to_string(), base_str.clone());
    vars.insert("PROJECT_SOURCE_DIR".to_string(), base_str);

    // Strip # comments while respecting quotes, then scan `cmd(arg1 arg2 ...)`
    let cleaned = strip_cmake_comments(cmake_str);
    let bytes = cleaned.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;

    while i < len {
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len {
            break;
        }
        let cmd_start = i;
        while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
            i += 1;
        }
        let cmd_name = cleaned[cmd_start..i].to_ascii_lowercase();
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i < len && bytes[i] == b'(' {
            let (raw_args, next_i) = parse_cmake_paren_args(&cleaned, i);
            i = next_i;
            let args: Vec<String> = raw_args
                .into_iter()
                .map(|a| expand_cmake_vars(&a, &vars))
                .collect();
            match cmd_name.as_str() {
                "set" if args.len() >= 2 => {
                    vars.insert(args[0].clone(), args[1..].join(";"));
                }
                "include_directories" => {
                    for a in args {
                        if matches!(a.as_str(), "AFTER" | "BEFORE" | "SYSTEM") || a.is_empty() {
                            continue;
                        }
                        push_unique_dir(&mut ctx.include_dirs, resolve_dir(base_dir, &a));
                    }
                }
                "target_include_directories" if args.len() >= 2 => {
                    for a in args.into_iter().skip(1) {
                        if matches!(
                            a.as_str(),
                            "PUBLIC" | "PRIVATE" | "INTERFACE" | "SYSTEM" | "BEFORE" | "AFTER"
                        ) || a.is_empty()
                        {
                            continue;
                        }
                        push_unique_dir(&mut ctx.include_dirs, resolve_dir(base_dir, &a));
                    }
                }
                "add_compile_definitions" => {
                    for a in args {
                        if !a.is_empty() {
                            insert_define(&mut ctx.defines, a.strip_prefix("-D").unwrap_or(&a));
                        }
                    }
                }
                "target_compile_definitions" if args.len() >= 2 => {
                    for a in args.into_iter().skip(1) {
                        if matches!(a.as_str(), "PUBLIC" | "PRIVATE" | "INTERFACE") || a.is_empty() {
                            continue;
                        }
                        insert_define(&mut ctx.defines, a.strip_prefix("-D").unwrap_or(&a));
                    }
                }
                "add_definitions" => {
                    for a in args {
                        if let Some(def) = a.strip_prefix("-D") {
                            if !def.is_empty() {
                                insert_define(&mut ctx.defines, def);
                            }
                        }
                    }
                }
                _ => {}
            }
        } else {
            i += 1;
        }
    }

    ctx
}

/// Discovers `CMakeLists.txt` and `compile_commands.json` near `start` (file or directory)
/// and returns a merged `BuildContext`.
pub fn discover_build_context(start: &Path) -> BuildContext {
    let mut ctx = BuildContext::default();
    let start_dir = if start.is_dir() {
        start.to_path_buf()
    } else {
        start
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."))
    };

    let mut search_dirs: Vec<PathBuf> = Vec::new();
    let mut cur: Option<&Path> = Some(start_dir.as_path());
    for _ in 0..3 {
        if let Some(d) = cur {
            search_dirs.push(d.to_path_buf());
            cur = d.parent().filter(|p| !p.as_os_str().is_empty());
        }
    }
    search_dirs.reverse();

    for dir in &search_dirs {
        let cmake_path = dir.join("CMakeLists.txt");
        if cmake_path.is_file() {
            if let Ok(text) = fs::read_to_string(&cmake_path) {
                let mut c = parse_cmake_lists(&text, dir);
                c.detected_files.push(cmake_path.display().to_string());
                ctx.merge(c);
            }
        }
    }

    for dir in &search_dirs {
        for cand in [
            dir.join("compile_commands.json"),
            dir.join("build").join("compile_commands.json"),
        ] {
            if cand.is_file() {
                if let Ok(text) = fs::read_to_string(&cand) {
                    if let Ok(mut c) = parse_compile_commands(&text, dir) {
                        c.detected_files.push(cand.display().to_string());
                        ctx.merge(c);
                    }
                }
            }
        }
    }

    ctx
}

fn insert_define(map: &mut BTreeMap<String, Option<String>>, raw: &str) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return;
    }
    if let Some((k, v)) = trimmed.split_once('=') {
        let key = k.trim().to_string();
        if !key.is_empty() {
            map.insert(key, Some(v.trim().to_string()));
        }
    } else {
        map.insert(trimmed.to_string(), None);
    }
}

fn resolve_dir(base: &Path, raw: &str) -> PathBuf {
    let p = Path::new(raw.trim());
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        base.join(p)
    }
}

fn push_unique_dir(list: &mut Vec<PathBuf>, dir: PathBuf) {
    if !list.contains(&dir) {
        list.push(dir);
    }
}

fn split_shell_args(cmd: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut in_dq = false;
    let mut in_sq = false;
    let mut escaped = false;

    for ch in cmd.chars() {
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
            } else {
                cur.push(ch);
            }
            continue;
        }
        if in_sq {
            if ch == '\'' {
                in_sq = false;
            } else {
                cur.push(ch);
            }
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '"' => in_dq = true,
            '\'' => in_sq = true,
            c if c.is_whitespace() => {
                if !cur.is_empty() {
                    args.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        args.push(cur);
    }
    args
}

fn strip_cmake_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut in_dq = false;
    let mut in_comment = false;
    let mut prev_bs = false;
    for ch in src.chars() {
        if in_comment {
            if ch == '\n' {
                in_comment = false;
                out.push('\n');
            }
            continue;
        }
        if in_dq {
            if ch == '"' && !prev_bs {
                in_dq = false;
            }
            prev_bs = ch == '\\' && !prev_bs;
            out.push(ch);
            continue;
        }
        if ch == '"' {
            in_dq = true;
            out.push(ch);
        } else if ch == '#' {
            in_comment = true;
        } else {
            out.push(ch);
        }
    }
    out
}

fn parse_cmake_paren_args(src: &str, open_idx: usize) -> (Vec<String>, usize) {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut i = open_idx + 1;
    let mut depth = 1usize;
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut in_dq = false;
    let mut prev_bs = false;

    while i < len && depth > 0 {
        let ch = src[i..].chars().next().unwrap();
        i += ch.len_utf8();
        if in_dq {
            if ch == '"' && !prev_bs {
                in_dq = false;
            } else {
                cur.push(ch);
            }
            prev_bs = ch == '\\' && !prev_bs;
            continue;
        }
        match ch {
            '"' => in_dq = true,
            '(' => {
                depth += 1;
                cur.push('(');
            }
            ')' => {
                depth -= 1;
                if depth == 0 {
                    if !cur.is_empty() {
                        args.push(cur);
                    }
                    return (args, i);
                }
                cur.push(')');
            }
            c if c.is_whitespace() => {
                if !cur.is_empty() {
                    args.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        args.push(cur);
    }
    (args, i)
}

fn expand_cmake_vars(arg: &str, vars: &HashMap<String, String>) -> String {
    let mut out = arg.to_string();
    for _ in 0..4 {
        let Some(start) = out.find("${") else {
            break;
        };
        let Some(end_rel) = out[start + 2..].find('}') else {
            break;
        };
        let var_name = &out[start + 2..start + 2 + end_rel];
        let replacement = vars.get(var_name).map(String::as_str).unwrap_or("");
        let mut next = String::with_capacity(out.len());
        next.push_str(&out[..start]);
        next.push_str(replacement);
        next.push_str(&out[start + 2 + end_rel + 1..]);
        out = next;
    }
    out
}

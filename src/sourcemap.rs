use crate::diagnostics::Language;
use crate::ir::{EnumVariantKind, Item, Program};
use crate::ir::visitor::fmt_type;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceMapEntry {
    pub ir_id: String,
    pub kind: String,
    pub name: String,
    pub src_start_line: usize,
    pub src_end_line: usize,
    pub dst_start_line: usize,
    pub dst_end_line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplanationEntry {
    pub target_line_start: usize,
    pub target_line_end: usize,
    pub category: String,
    pub title_en: String,
    pub title_tr: String,
    pub reason_en: String,
    pub reason_tr: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrNodeView {
    pub ir_id: String,
    pub kind: String,
    pub label: String,
    pub indent: usize,
}

/// Builds a structured IR node list with deterministic IDs for the IR Inspector.
pub fn build_ir_nodes(program: &Program) -> Vec<IrNodeView> {
    let mut nodes = Vec::new();
    for item in &program.items {
        match item {
            Item::Const(c) => nodes.push(IrNodeView {
                ir_id: format!("const:{}", c.name),
                kind: "const".to_string(),
                label: format!("const {}: {}", c.name, fmt_type(&c.ty)),
                indent: 1,
            }),
            Item::TypeAlias { name, ty } => nodes.push(IrNodeView {
                ir_id: format!("type:{}", name),
                kind: "type".to_string(),
                label: format!("type {} = {}", name, fmt_type(ty)),
                indent: 1,
            }),
            Item::GlobalVar { name, ty, .. } => nodes.push(IrNodeView {
                ir_id: format!("global:{}", name),
                kind: "global".to_string(),
                label: format!("global {}: {}", name, fmt_type(ty)),
                indent: 1,
            }),
            Item::Struct(s) => {
                nodes.push(IrNodeView {
                    ir_id: format!("struct:{}", s.name),
                    kind: "struct".to_string(),
                    label: format!("struct {} ({} fields)", s.name, s.fields.len()),
                    indent: 1,
                });
                for f in &s.fields {
                    nodes.push(IrNodeView {
                        ir_id: format!("struct:{}", s.name),
                        kind: "field".to_string(),
                        label: format!("{}: {}", f.name, fmt_type(&f.ty)),
                        indent: 2,
                    });
                }
            }
            Item::Enum(e) => {
                nodes.push(IrNodeView {
                    ir_id: format!("enum:{}", e.name),
                    kind: "enum".to_string(),
                    label: format!("enum {} ({} variants)", e.name, e.variants.len()),
                    indent: 1,
                });
                for v in &e.variants {
                    let vlabel = match &v.fields {
                        EnumVariantKind::Unit => v.name.clone(),
                        EnumVariantKind::Tuple(tys) => {
                            let ts: Vec<String> = tys.iter().map(fmt_type).collect();
                            format!("{}({})", v.name, ts.join(", "))
                        }
                        EnumVariantKind::Struct(fields) => {
                            let fs: Vec<String> = fields
                                .iter()
                                .map(|f| format!("{}: {}", f.name, fmt_type(&f.ty)))
                                .collect();
                            format!("{} {{ {} }}", v.name, fs.join(", "))
                        }
                    };
                    nodes.push(IrNodeView {
                        ir_id: format!("enum:{}", e.name),
                        kind: "variant".to_string(),
                        label: vlabel,
                        indent: 2,
                    });
                }
            }
            Item::Impl(imp) => {
                nodes.push(IrNodeView {
                    ir_id: format!("impl:{}", imp.target),
                    kind: "impl".to_string(),
                    label: format!("impl {} ({} methods)", imp.target, imp.methods.len()),
                    indent: 1,
                });
                for m in &imp.methods {
                    nodes.push(IrNodeView {
                        ir_id: format!("impl:{}::{}", imp.target, m.name),
                        kind: "method".to_string(),
                        label: format!(
                            "fn {}({} params) -> {} [{} stmts]",
                            m.name,
                            m.params.len(),
                            fmt_type(&m.return_type),
                            m.body.len()
                        ),
                        indent: 2,
                    });
                }
            }
            Item::Function(f) => nodes.push(IrNodeView {
                ir_id: format!("fn:{}", f.name),
                kind: "fn".to_string(),
                label: format!(
                    "fn {}({} params) -> {} [{} stmts]",
                    f.name,
                    f.params.len(),
                    fmt_type(&f.return_type),
                    f.body.len()
                ),
                indent: 1,
            }),
        }
    }
    nodes
}

fn find_block_end(lines: &[&str], start_idx: usize) -> usize {
    let mut depth = 0i32;
    let mut opened = false;
    for (idx, line) in lines.iter().enumerate().skip(start_idx) {
        for ch in line.chars() {
            if ch == '{' {
                depth += 1;
                opened = true;
            } else if ch == '}' {
                depth -= 1;
            }
        }
        if opened && depth <= 0 {
            return idx + 1;
        }
        if !opened && line.trim_end().ends_with(';') {
            return idx + 1;
        }
    }
    (start_idx + 1).min(lines.len())
}

fn find_item_span(code: &str, kind: &str, name: &str, lang: Language) -> Option<(usize, usize)> {
    let lines: Vec<&str> = code.lines().collect();
    let lower_name = name.to_ascii_lowercase();
    for (idx, raw) in lines.iter().enumerate() {
        let t = raw.trim();
        if t.is_empty() || t.starts_with("//") || t.starts_with('#') {
            continue;
        }
        let matched = match (kind, lang) {
            ("struct", _) => {
                (t.contains(&format!("struct {}", name)) || t.contains(&format!("class {}", name)))
                    && (t.contains('{') || lines.get(idx + 1).is_some_and(|n| n.contains('{')))
            }
            ("enum", _) => {
                (t.contains(&format!("enum {}", name))
                    || t.contains(&format!("enum class {}", name))
                    || t.contains(&format!("struct {}", name)))
                    && (t.contains('{') || lines.get(idx + 1).is_some_and(|n| n.contains('{')))
            }
            ("const", _) => {
                (t.contains("const ") || t.contains("constexpr "))
                    && (t.contains(&format!(" {}", name)) || t.contains(&format!(" {}:", name)))
            }
            ("type", _) => t.contains(&format!("type {}", name)) || t.contains(&format!("using {}", name)),
            ("fn" | "method", Language::Rust) => {
                t.contains(&format!("fn {}(", name))
                    || t.contains(&format!("fn {}<", name))
                    || t.contains(&format!("fn {}(", lower_name))
            }
            ("fn" | "method", Language::Cpp) => {
                (t.contains(&format!("{}(", name)) || t.contains(&format!("{}(", lower_name)))
                    && !t.ends_with(';')
                    && (t.contains('{') || lines.get(idx + 1).is_some_and(|n| n.trim_start().starts_with('{')))
            }
            _ => false,
        };
        if matched {
            let end_line = find_block_end(&lines, idx);
            return Some((idx + 1, end_line));
        }
    }
    None
}

/// Computes bidirectional `SourceMapEntry` list and `IrNodeView` list.
pub fn build_source_map_and_ir_nodes(
    program: &Program,
    src_code: &str,
    dst_code: &str,
    from: Language,
    to: Language,
) -> (Vec<SourceMapEntry>, Vec<IrNodeView>) {
    let nodes = build_ir_nodes(program);
    let mut entries = Vec::new();

    for item in &program.items {
        let (ir_id, kind, name) = match item {
            Item::Struct(s) if !s.is_forward_decl => (format!("struct:{}", s.name), "struct", s.name.as_str()),
            Item::Enum(e) => (format!("enum:{}", e.name), "enum", e.name.as_str()),
            Item::Const(c) => (format!("const:{}", c.name), "const", c.name.as_str()),
            Item::TypeAlias { name, .. } => (format!("type:{}", name), "type", name.as_str()),
            Item::Function(f) => (format!("fn:{}", f.name), "fn", f.name.as_str()),
            Item::Impl(imp) => {
                for m in &imp.methods {
                    if m.is_constructor || m.operator_op.is_some() {
                        continue;
                    }
                    let mid = format!("impl:{}::{}", imp.target, m.name);
                    if let (Some((ss, se)), Some((ds, de))) = (
                        find_item_span(src_code, "method", &m.name, from),
                        find_item_span(dst_code, "method", &m.name, to),
                    ) {
                        entries.push(SourceMapEntry {
                            ir_id: mid.clone(),
                            kind: "method".to_string(),
                            name: m.name.clone(),
                            src_start_line: ss,
                            src_end_line: se,
                            dst_start_line: ds,
                            dst_end_line: de,
                        });
                        align_body_lines(
                            src_code,
                            dst_code,
                            ss,
                            se,
                            ds,
                            de,
                            &mid,
                            &m.name,
                            &mut entries,
                        );
                    }
                }
                continue;
            }
            _ => continue,
        };

        if let (Some((ss, se)), Some((ds, de))) = (
            find_item_span(src_code, kind, name, from),
            find_item_span(dst_code, kind, name, to),
        ) {
            entries.push(SourceMapEntry {
                ir_id: ir_id.clone(),
                kind: kind.to_string(),
                name: name.to_string(),
                src_start_line: ss,
                src_end_line: se,
                dst_start_line: ds,
                dst_end_line: de,
            });

            // Add statement-level sub-line mappings inside function bodies using token-aware alignment
            if kind == "fn" && se > ss + 1 && de > ds + 1 {
                align_body_lines(
                    src_code,
                    dst_code,
                    ss,
                    se,
                    ds,
                    de,
                    &ir_id,
                    name,
                    &mut entries,
                );
            }
        }
    }

    (entries, nodes)
}

fn tokenize_line_for_align(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let trimmed = line.trim();
    if trimmed.contains("println!")
        || trimmed.contains("eprintln!")
        || trimmed.contains("std::cout")
        || trimmed.contains("std::cerr")
        || trimmed.contains("printf(")
    {
        tokens.push("__io__".to_string());
    }
    if trimmed.starts_with("let ") || trimmed.contains(" = ") {
        tokens.push("__assign__".to_string());
    }
    let mut cur = String::new();
    for ch in trimmed.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            cur.push(ch);
        } else if !cur.is_empty() {
            let tok = std::mem::take(&mut cur);
            if !is_align_noise_token(&tok) {
                tokens.push(tok.to_ascii_lowercase());
            }
        }
    }
    if !cur.is_empty() && !is_align_noise_token(&cur) {
        tokens.push(cur.to_ascii_lowercase());
    }
    tokens
}

fn is_align_noise_token(tok: &str) -> bool {
    matches!(
        tok,
        "let"
            | "mut"
            | "const"
            | "auto"
            | "var"
            | "int"
            | "int32_t"
            | "int64_t"
            | "uint32_t"
            | "uint64_t"
            | "i32"
            | "i64"
            | "u32"
            | "u64"
            | "usize"
            | "isize"
            | "f32"
            | "f64"
            | "double"
            | "float"
            | "bool"
            | "std"
            | "cout"
            | "cerr"
            | "endl"
            | "println"
            | "eprintln"
            | "as"
            | "static_cast"
    )
}

fn line_similarity(a: &[String], b: &[String]) -> i32 {
    if a.is_empty() || b.is_empty() {
        return 0;
    }
    let mut shared = 0i32;
    let mut used = vec![false; b.len()];
    for ta in a {
        for (idx, tb) in b.iter().enumerate() {
            if !used[idx] && ta == tb {
                used[idx] = true;
                shared += 1;
                break;
            }
        }
    }
    if shared == 0 {
        return -5;
    }
    (shared * 200) / ((a.len() + b.len()) as i32)
}

#[allow(clippy::too_many_arguments)]
fn align_body_lines(
    src_code: &str,
    dst_code: &str,
    ss: usize,
    se: usize,
    ds: usize,
    de: usize,
    ir_id: &str,
    name: &str,
    entries: &mut Vec<SourceMapEntry>,
) {
    if se <= ss + 1 || de <= ds + 1 {
        return;
    }
    let src_all: Vec<&str> = src_code.lines().collect();
    let dst_all: Vec<&str> = dst_code.lines().collect();

    let extract = |lines: &[&str], start: usize, end: usize| -> Vec<(usize, Vec<String>)> {
        let mut out = Vec::new();
        for lno in (start + 1)..end {
            if let Some(raw) = lines.get(lno - 1) {
                let t = raw.trim();
                if t.is_empty() || t == "{" || t == "}" || t == "};" || t.starts_with("//") {
                    continue;
                }
                out.push((lno, tokenize_line_for_align(raw)));
            }
        }
        out
    };

    let s_items = extract(&src_all, ss, se);
    let d_items = extract(&dst_all, ds, de);
    if s_items.is_empty() || d_items.is_empty() {
        return;
    }

    let m = s_items.len();
    let n = d_items.len();
    let mut dp = vec![vec![0i32; n + 1]; m + 1];
    // Track choice: 0 = diag (match), 1 = up (skip src), 2 = left (skip dst)
    let mut choice = vec![vec![0u8; n + 1]; m + 1];

    for i in 1..=m {
        dp[i][0] = dp[i - 1][0] - 1;
        choice[i][0] = 1;
    }
    for j in 1..=n {
        dp[0][j] = 0;
        choice[0][j] = 2;
    }

    for i in 1..=m {
        for j in 1..=n {
            let diag = dp[i - 1][j - 1] + line_similarity(&s_items[i - 1].1, &d_items[j - 1].1);
            let up = dp[i - 1][j] - 1;
            let left = dp[i][j - 1];
            if diag >= up && diag >= left {
                dp[i][j] = diag;
                choice[i][j] = 0;
            } else if left >= up {
                dp[i][j] = left;
                choice[i][j] = 2;
            } else {
                dp[i][j] = up;
                choice[i][j] = 1;
            }
        }
    }

    let mut matched: Vec<(usize, usize)> = Vec::new();
    let (mut i, mut j) = (m, n);
    while i > 0 || j > 0 {
        match choice[i][j] {
            0 if i > 0 && j > 0 => {
                matched.push((s_items[i - 1].0, d_items[j - 1].0));
                i -= 1;
                j -= 1;
            }
            1 if i > 0 => {
                let fallback_d = if j > 0 { d_items[j - 1].0 } else { d_items[0].0 };
                matched.push((s_items[i - 1].0, fallback_d));
                i -= 1;
            }
            _ => {
                j = j.saturating_sub(1);
            }
        }
    }
    matched.reverse();

    for (s_line, d_line) in matched {
        entries.push(SourceMapEntry {
            ir_id: ir_id.to_string(),
            kind: "stmt".to_string(),
            name: name.to_string(),
            src_start_line: s_line,
            src_end_line: s_line,
            dst_start_line: d_line,
            dst_end_line: d_line,
        });
    }
}

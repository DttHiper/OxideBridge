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
                            ir_id: mid,
                            kind: "method".to_string(),
                            name: m.name.clone(),
                            src_start_line: ss,
                            src_end_line: se,
                            dst_start_line: ds,
                            dst_end_line: de,
                        });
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

            // Add statement-level sub-line mappings inside function bodies
            if kind == "fn" && se > ss + 1 && de > ds + 1 {
                let src_inner = se - ss - 1;
                let dst_inner = de - ds - 1;
                for offset in 1..=src_inner {
                    let s_line = ss + offset;
                    let mapped = ds + 1 + ((offset - 1) * dst_inner) / src_inner.max(1);
                    let d_line = mapped.min(de - 1);
                    entries.push(SourceMapEntry {
                        ir_id: ir_id.clone(),
                        kind: "stmt".to_string(),
                        name: name.to_string(),
                        src_start_line: s_line,
                        src_end_line: s_line,
                        dst_start_line: d_line,
                        dst_end_line: d_line,
                    });
                }
            }
        }
    }

    (entries, nodes)
}

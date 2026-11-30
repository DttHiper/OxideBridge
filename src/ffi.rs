use crate::backend::cpp_gen::cpp_type;
use crate::backend::rust_gen::rust_type_with_poly;
use crate::backend::{sanitize_cpp_ident, sanitize_rust_ident};
use crate::diagnostics::TranspileError;
use crate::frontend::cpp::lexer::{tokenize, Token, TokenKind};
use crate::frontend::cpp::parse_cpp;
use crate::frontend::cpp::preproc::preprocess;
use crate::frontend::rust::parse_rust;
use crate::ir::{EnumVariantKind, Item, Type};
use std::collections::HashSet;
use std::fmt::Write;

#[derive(Debug, Clone)]
struct CppProto {
    name: String,
    params: Vec<(String, Type)>,
    ret: Type,
}

fn c_ffi_type(ty: &Type) -> String {
    match ty {
        Type::Void => "void".to_string(),
        Type::Bool => "bool".to_string(),
        Type::Char => "char".to_string(),
        Type::I8 => "int8_t".to_string(),
        Type::I16 => "int16_t".to_string(),
        Type::I32 => "int32_t".to_string(),
        Type::I64 => "int64_t".to_string(),
        Type::ISize => "ptrdiff_t".to_string(),
        Type::U8 => "uint8_t".to_string(),
        Type::U16 => "uint16_t".to_string(),
        Type::U32 => "uint32_t".to_string(),
        Type::U64 => "uint64_t".to_string(),
        Type::USize => "size_t".to_string(),
        Type::F32 => "float".to_string(),
        Type::F64 => "double".to_string(),
        Type::StaticStr | Type::StrSlice { .. } => "const char*".to_string(),
        Type::Slice { inner, mutable, .. } => {
            if *mutable {
                format!("{}*", c_ffi_type(inner))
            } else {
                format!("const {}*", c_ffi_type(inner))
            }
        }
        Type::Cow { .. } => "const char*".to_string(),
        Type::RawPtr { inner, mutable } => {
            if *mutable {
                format!("{}*", c_ffi_type(inner))
            } else {
                format!("const {}*", c_ffi_type(inner))
            }
        }
        Type::Ref { inner, mutable } => {
            if *mutable {
                format!("{}*", c_ffi_type(inner))
            } else {
                format!("const {}*", c_ffi_type(inner))
            }
        }
        Type::Named(n) => sanitize_cpp_ident(n),
        other => cpp_type(other),
    }
}

fn rust_ffi_type(ty: &Type) -> String {
    let empty = HashSet::new();
    match ty {
        Type::StaticStr => "*const std::os::raw::c_char".to_string(),
        Type::Char => "std::os::raw::c_char".to_string(),
        Type::RawPtr { inner, mutable } => {
            if **inner == Type::Void {
                if *mutable {
                    "*mut std::ffi::c_void".to_string()
                } else {
                    "*const std::ffi::c_void".to_string()
                }
            } else if **inner == Type::Char && !*mutable {
                "*const std::os::raw::c_char".to_string()
            } else if *mutable {
                format!("*mut {}", rust_ffi_type(inner))
            } else {
                format!("*const {}", rust_ffi_type(inner))
            }
        }
        other => rust_type_with_poly(other, &empty),
    }
}

fn parse_tok_type(tokens: &[Token], pos: &mut usize) -> Option<Type> {
    let mut is_const = false;
    let mut is_unsigned = false;
    while *pos < tokens.len() {
        match &tokens[*pos].kind {
            TokenKind::KwConst | TokenKind::KwConstexpr => {
                is_const = true;
                *pos += 1;
            }
            TokenKind::KwUnsigned => {
                is_unsigned = true;
                *pos += 1;
            }
            TokenKind::KwSigned => {
                *pos += 1;
            }
            TokenKind::KwStruct | TokenKind::KwEnum => {
                *pos += 1;
            }
            _ => break,
        }
    }
    if *pos >= tokens.len() {
        return None;
    }
    let mut ty = match &tokens[*pos].kind {
        TokenKind::KwVoid => {
            *pos += 1;
            Type::Void
        }
        TokenKind::KwBool => {
            *pos += 1;
            Type::Bool
        }
        TokenKind::KwChar => {
            *pos += 1;
            if is_unsigned { Type::U8 } else { Type::Char }
        }
        TokenKind::KwShort => {
            *pos += 1;
            if is_unsigned { Type::U16 } else { Type::I16 }
        }
        TokenKind::KwInt => {
            *pos += 1;
            if is_unsigned { Type::U32 } else { Type::I32 }
        }
        TokenKind::KwLong => {
            *pos += 1;
            if matches!(tokens.get(*pos).map(|t| &t.kind), Some(TokenKind::KwLong)) {
                *pos += 1;
            }
            if is_unsigned { Type::U64 } else { Type::I64 }
        }
        TokenKind::KwFloat => {
            *pos += 1;
            Type::F32
        }
        TokenKind::KwDouble => {
            *pos += 1;
            Type::F64
        }
        TokenKind::KwSizeT => {
            *pos += 1;
            Type::USize
        }
        TokenKind::KwPtrdiffT => {
            *pos += 1;
            Type::ISize
        }
        TokenKind::KwInt8T => {
            *pos += 1;
            Type::I8
        }
        TokenKind::KwInt16T => {
            *pos += 1;
            Type::I16
        }
        TokenKind::KwInt32T => {
            *pos += 1;
            Type::I32
        }
        TokenKind::KwInt64T => {
            *pos += 1;
            Type::I64
        }
        TokenKind::KwUint8T => {
            *pos += 1;
            Type::U8
        }
        TokenKind::KwUint16T => {
            *pos += 1;
            Type::U16
        }
        TokenKind::KwUint32T => {
            *pos += 1;
            Type::U32
        }
        TokenKind::KwUint64T => {
            *pos += 1;
            Type::U64
        }
        TokenKind::Ident(s) => {
            let mut name = s.clone();
            *pos += 1;
            while matches!(tokens.get(*pos).map(|t| &t.kind), Some(TokenKind::ColonColon)) {
                *pos += 1;
                if let Some(TokenKind::Ident(seg)) = tokens.get(*pos).map(|t| &t.kind) {
                    name = seg.clone();
                    *pos += 1;
                }
            }
            match name.as_str() {
                "size_t" => Type::USize,
                "int32_t" => Type::I32,
                "int64_t" => Type::I64,
                "uint32_t" => Type::U32,
                "uint64_t" => Type::U64,
                "uint8_t" => Type::U8,
                "int8_t" => Type::I8,
                _ => Type::Named(name),
            }
        }
        _ => return None,
    };

    while *pos < tokens.len() {
        match &tokens[*pos].kind {
            TokenKind::Star => {
                *pos += 1;
                ty = Type::RawPtr {
                    inner: Box::new(ty),
                    mutable: !is_const,
                };
                is_const = false;
            }
            TokenKind::Amp => {
                *pos += 1;
                ty = Type::Ref {
                    inner: Box::new(ty),
                    mutable: !is_const,
                };
            }
            _ => break,
        }
    }
    Some(ty)
}

fn extract_cpp_prototypes(header_src: &str) -> Vec<CppProto> {
    let pre = preprocess(header_src);
    let Ok(tokens) = tokenize(&pre) else {
        return Vec::new();
    };
    let mut protos = Vec::new();
    let mut i = 0usize;
    let mut brace_depth = 0usize;

    while i < tokens.len() {
        match &tokens[i].kind {
            TokenKind::Eof => break,
            TokenKind::LBrace => {
                brace_depth += 1;
                i += 1;
                continue;
            }
            TokenKind::RBrace => {
                brace_depth = brace_depth.saturating_sub(1);
                i += 1;
                continue;
            }
            TokenKind::KwExtern => {
                i += 1;
                if matches!(tokens.get(i).map(|t| &t.kind), Some(TokenKind::StringLit(_))) {
                    i += 1;
                    if matches!(tokens.get(i).map(|t| &t.kind), Some(TokenKind::LBrace)) {
                        // Enter extern "C" { ... } without incrementing brace_depth barrier
                        i += 1;
                        continue;
                    }
                }
                continue;
            }
            TokenKind::KwStruct | TokenKind::KwClass | TokenKind::KwEnum | TokenKind::KwUnion
                if brace_depth == 0 =>
            {
                // Skip type definition until ';'
                let mut d = 0usize;
                while i < tokens.len() && !matches!(tokens[i].kind, TokenKind::Eof) {
                    match tokens[i].kind {
                        TokenKind::LBrace => d += 1,
                        TokenKind::RBrace => d = d.saturating_sub(1),
                        TokenKind::Semi if d == 0 => {
                            i += 1;
                            break;
                        }
                        _ => {}
                    }
                    i += 1;
                }
                continue;
            }
            TokenKind::KwTypedef | TokenKind::KwUsing => {
                while i < tokens.len()
                    && !matches!(tokens[i].kind, TokenKind::Semi | TokenKind::Eof)
                {
                    i += 1;
                }
                i += 1;
                continue;
            }
            _ => {}
        }

        if brace_depth == 0 {
            let mut p = i;
            if matches!(tokens.get(p).map(|t| &t.kind), Some(TokenKind::KwInline | TokenKind::KwStatic)) {
                p += 1;
            }
            if let Some(ret) = parse_tok_type(&tokens, &mut p) {
                if let Some(TokenKind::Ident(fn_name)) = tokens.get(p).map(|t| &t.kind).cloned() {
                    p += 1;
                    if matches!(tokens.get(p).map(|t| &t.kind), Some(TokenKind::LParen)) {
                        p += 1;
                        let mut params = Vec::new();
                        let mut ok = true;
                        let mut arg_idx = 0usize;
                        while p < tokens.len()
                            && !matches!(tokens[p].kind, TokenKind::RParen | TokenKind::Eof)
                        {
                            if matches!(tokens[p].kind, TokenKind::KwVoid)
                                && matches!(tokens.get(p + 1).map(|t| &t.kind), Some(TokenKind::RParen))
                            {
                                p += 1;
                                break;
                            }
                            let Some(pty) = parse_tok_type(&tokens, &mut p) else {
                                ok = false;
                                break;
                            };
                            let pname = if let Some(TokenKind::Ident(n)) = tokens.get(p).map(|t| &t.kind) {
                                p += 1;
                                n.clone()
                            } else {
                                format!("arg{}", arg_idx)
                            };
                            arg_idx += 1;
                            params.push((pname, pty));
                            if matches!(tokens.get(p).map(|t| &t.kind), Some(TokenKind::Comma)) {
                                p += 1;
                            } else {
                                break;
                            }
                        }
                        if ok && matches!(tokens.get(p).map(|t| &t.kind), Some(TokenKind::RParen)) {
                            p += 1;
                            while matches!(tokens.get(p).map(|t| &t.kind), Some(TokenKind::KwNoexcept)) {
                                p += 1;
                            }
                            if matches!(tokens.get(p).map(|t| &t.kind), Some(TokenKind::Semi)) {
                                protos.push(CppProto {
                                    name: fn_name,
                                    params,
                                    ret,
                                });
                                i = p + 1;
                                continue;
                            }
                        }
                    }
                }
            }
        }
        i += 1;
    }

    protos
}

fn normalize_c_typedef_aggregates(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut i = 0usize;
    let bytes = src.as_bytes();
    while i < bytes.len() {
        let rest = &src[i..];
        let kw_kind = if rest.starts_with("typedef struct")
            && rest[14..].starts_with(|c: char| c.is_whitespace() || c == '{')
        {
            Some(("struct", 14))
        } else if rest.starts_with("typedef enum")
            && rest[12..].starts_with(|c: char| c.is_whitespace() || c == '{')
        {
            Some(("enum", 12))
        } else {
            None
        };
        if let Some((kw, kw_len)) = kw_kind {
            if let Some(brace_rel) = rest[kw_len..].find('{') {
                let before_brace = rest[kw_len..kw_len + brace_rel].trim();
                if before_brace.split_whitespace().count() <= 1
                    && !before_brace.contains(';')
                    && !before_brace.contains('(')
                {
                    let brace_abs = i + kw_len + brace_rel;
                    let mut depth = 0usize;
                    let mut j = brace_abs;
                    while j < bytes.len() {
                        if bytes[j] == b'{' {
                            depth += 1;
                        } else if bytes[j] == b'}' {
                            depth -= 1;
                            if depth == 0 {
                                j += 1;
                                break;
                            }
                        }
                        j += 1;
                    }
                    if depth == 0 {
                        if let Some(semi_rel) = src[j..].find(';') {
                            let alias = src[j..j + semi_rel].trim();
                            if !alias.is_empty()
                                && alias.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                            {
                                let body = &src[brace_abs..j];
                                let _ = write!(out, "{} {} {};", kw, alias, body);
                                i = j + semi_rel + 1;
                                continue;
                            }
                        }
                    }
                }
            }
        }
        let ch = src[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// Generates a safe Rust FFI wrapper module (`#[repr(C)]` + `extern "C"`) from a C/C++ header.
pub fn generate_rust_ffi_from_cpp_header(
    header_src: &str,
    lib_name: Option<&str>,
) -> Result<String, TranspileError> {
    let normalized = normalize_c_typedef_aggregates(header_src);
    let prog = parse_cpp(&normalized)?;
    let protos = extract_cpp_prototypes(header_src);
    let empty = HashSet::new();

    let mut out = String::new();
    let _ = writeln!(out, "// Generated by OxideBridge FFI Generator (C/C++ Header -> Rust)");
    let _ = writeln!(out, "#![allow(non_camel_case_types, non_snake_case, dead_code)]\n");

    for item in &prog.items {
        match item {
            Item::TypeAlias { name, ty } => {
                let _ = writeln!(
                    out,
                    "pub type {} = {};",
                    sanitize_rust_ident(name),
                    rust_ffi_type(ty)
                );
            }
            Item::Enum(e) => {
                let _ = writeln!(out, "#[repr(C)]\n#[derive(Debug, Clone, Copy, PartialEq, Eq)]");
                let _ = writeln!(out, "pub enum {} {{", sanitize_rust_ident(&e.name));
                for v in &e.variants {
                    let _ = writeln!(out, "    {},", sanitize_rust_ident(&v.name));
                }
                let _ = writeln!(out, "}}\n");
            }
            Item::Struct(s) if !s.is_forward_decl => {
                let _ = writeln!(out, "#[repr(C)]\n#[derive(Debug, Clone, Copy)]");
                let _ = writeln!(out, "pub struct {} {{", sanitize_rust_ident(&s.name));
                for f in &s.fields {
                    let _ = writeln!(
                        out,
                        "    pub {}: {},",
                        sanitize_rust_ident(&f.name),
                        rust_ffi_type(&f.ty)
                    );
                }
                let _ = writeln!(out, "}}\n");
            }
            _ => {}
        }
    }

    if !protos.is_empty() {
        if let Some(lib) = lib_name.filter(|s| !s.trim().is_empty()) {
            let _ = writeln!(out, "#[link(name = \"{}\")]", lib.trim());
        }
        let _ = writeln!(out, "extern \"C\" {{");
        for p in &protos {
            let ps: Vec<String> = p
                .params
                .iter()
                .map(|(n, t)| format!("{}: {}", sanitize_rust_ident(n), rust_ffi_type(t)))
                .collect();
            let ret = if p.ret == Type::Void {
                String::new()
            } else {
                format!(" -> {}", rust_ffi_type(&p.ret))
            };
            let _ = writeln!(
                out,
                "    pub fn {}({}){};",
                sanitize_rust_ident(&p.name),
                ps.join(", "),
                ret
            );
        }
        let _ = writeln!(out, "}}\n");

        // Safe Rust wrapper functions
        for p in &protos {
            let mut safe_params = Vec::new();
            let mut prep_stmts = Vec::new();
            let mut call_args = Vec::new();
            for (n, t) in &p.params {
                let sname = sanitize_rust_ident(n);
                match t {
                    Type::RawPtr { inner, mutable: false } if **inner == Type::Char => {
                        safe_params.push(format!("{}: &str", sname));
                        prep_stmts.push(format!(
                            "    let __c_{} = std::ffi::CString::new({}).expect(\"FFI string contains NUL\");",
                            sname, sname
                        ));
                        call_args.push(format!("__c_{}.as_ptr()", sname));
                    }
                    Type::RawPtr { inner, mutable } if **inner != Type::Void => {
                        let itype = rust_type_with_poly(inner, &empty);
                        if *mutable {
                            safe_params.push(format!("{}: &mut {}", sname, itype));
                            call_args.push(format!("{} as *mut {}", sname, itype));
                        } else {
                            safe_params.push(format!("{}: &{}", sname, itype));
                            call_args.push(format!("{} as *const {}", sname, itype));
                        }
                    }
                    _ => {
                        safe_params.push(format!("{}: {}", sname, rust_ffi_type(t)));
                        call_args.push(sname);
                    }
                }
            }
            let ret = if p.ret == Type::Void {
                String::new()
            } else {
                format!(" -> {}", rust_ffi_type(&p.ret))
            };
            let fn_ident = sanitize_rust_ident(&p.name);
            let _ = writeln!(
                out,
                "pub fn safe_{}({}){} {{",
                fn_ident,
                safe_params.join(", "),
                ret
            );
            for prep in prep_stmts {
                let _ = writeln!(out, "{}", prep);
            }
            let _ = writeln!(
                out,
                "    unsafe {{ {}({}) }}",
                fn_ident,
                call_args.join(", ")
            );
            let _ = writeln!(out, "}}\n");
        }
    }

    Ok(out)
}

/// Generates a C/C++-compatible `.h` header from Rust `#[repr(C)]` types and `pub extern "C" fn` items.
pub fn generate_c_header_from_rust(
    rust_src: &str,
    guard_name: Option<&str>,
) -> Result<String, TranspileError> {
    let prog = parse_rust(rust_src)?;
    let guard = guard_name
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_ascii_uppercase())
        .unwrap_or_else(|| "OXIDE_FFI_BRIDGE_H".to_string());

    let mut out = String::new();
    let _ = writeln!(out, "/* Generated by OxideBridge FFI Generator (Rust -> C/C++ Header) */");
    let _ = writeln!(out, "#ifndef {}", guard);
    let _ = writeln!(out, "#define {}\n", guard);
    let _ = writeln!(out, "#include <stdint.h>");
    let _ = writeln!(out, "#include <stdbool.h>");
    let _ = writeln!(out, "#include <stddef.h>\n");
    let _ = writeln!(out, "#ifdef __cplusplus\nextern \"C\" {{\n#endif\n");

    let has_repr_c_types = prog.items.iter().any(|it| match it {
        Item::Struct(s) => s.is_repr_c,
        Item::Enum(e) => e.is_repr_c,
        _ => false,
    });
    let has_extern_fns = prog
        .items
        .iter()
        .any(|it| matches!(it, Item::Function(f) if f.is_extern));

    for item in &prog.items {
        match item {
            Item::TypeAlias { name, ty } => {
                let _ = writeln!(
                    out,
                    "typedef {} {};\n",
                    c_ffi_type(ty),
                    sanitize_cpp_ident(name)
                );
            }
            Item::Enum(e) if !has_repr_c_types || e.is_repr_c => {
                let ename = sanitize_cpp_ident(&e.name);
                let _ = writeln!(out, "typedef enum {{");
                for (idx, v) in e.variants.iter().enumerate() {
                    if matches!(v.fields, EnumVariantKind::Unit) {
                        let comma = if idx + 1 < e.variants.len() { "," } else { "" };
                        let _ = writeln!(out, "    {}_{}{}", ename, sanitize_cpp_ident(&v.name), comma);
                    }
                }
                let _ = writeln!(out, "}} {};\n", ename);
            }
            Item::Struct(s) if !has_repr_c_types || s.is_repr_c => {
                let sname = sanitize_cpp_ident(&s.name);
                let _ = writeln!(out, "typedef struct {} {{", sname);
                for f in &s.fields {
                    let _ = writeln!(
                        out,
                        "    {} {};",
                        c_ffi_type(&f.ty),
                        sanitize_cpp_ident(&f.name)
                    );
                }
                let _ = writeln!(out, "}} {};\n", sname);
            }
            Item::Function(f) if (has_extern_fns && f.is_extern) || (!has_extern_fns && f.is_pub && f.name != "main") => {
                let ps: Vec<String> = if f.params.is_empty() {
                    vec!["void".to_string()]
                } else {
                    f.params
                        .iter()
                        .map(|p| format!("{} {}", c_ffi_type(&p.ty), sanitize_cpp_ident(&p.name)))
                        .collect()
                };
                let _ = writeln!(
                    out,
                    "{} {}({});",
                    c_ffi_type(&f.return_type),
                    sanitize_cpp_ident(&f.name),
                    ps.join(", ")
                );
            }
            _ => {}
        }
    }

    let _ = writeln!(out, "\n#ifdef __cplusplus\n}}\n#endif");
    let _ = writeln!(out, "#endif /* {} */", guard);
    Ok(out)
}

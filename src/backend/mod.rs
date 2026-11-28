pub mod cpp_gen;
pub mod rust_gen;

/// Sanitizes an identifier for C++20 output, avoiding reserved keywords.
pub fn sanitize_cpp_ident(name: &str) -> String {
    match name {
        "new" => "create".to_string(),
        "delete" => "del_".to_string(),
        "class" => "cls_".to_string(),
        "default" => "default_".to_string(),
        "switch" => "switch_".to_string(),
        "template" => "tmpl_".to_string(),
        "operator" => "op_".to_string(),
        "this" => "this_".to_string(),
        "virtual" => "virtual_".to_string(),
        "friend" => "friend_".to_string(),
        "namespace" => "ns_".to_string(),
        "using" => "using_".to_string(),
        "auto" => "auto_".to_string(),
        "register" => "reg_".to_string(),
        "inline" => "inline_".to_string(),
        "export" => "export_".to_string(),
        "import" => "import_".to_string(),
        "module" => "module_".to_string(),
        "concept" => "concept_".to_string(),
        "requires" => "requires_".to_string(),
        "catch" => "catch_".to_string(),
        "try" => "try_".to_string(),
        "throw" => "throw_".to_string(),
        _ => name.to_string(),
    }
}

/// Sanitizes an identifier for Rust output, avoiding reserved keywords.
pub fn sanitize_rust_ident(name: &str) -> String {
    match name {
        "match" => "match_".to_string(),
        "type" => "type_".to_string(),
        "ref" => "ref_".to_string(),
        "in" => "in_".to_string(),
        "mod" => "mod_".to_string(),
        "fn" => "fn_".to_string(),
        "impl" => "impl_".to_string(),
        "loop" => "loop_".to_string(),
        "let" => "let_".to_string(),
        "mut" => "mut_".to_string(),
        "trait" => "trait_".to_string(),
        "where" => "where_".to_string(),
        "async" => "async_".to_string(),
        "await" => "await_".to_string(),
        "crate" => "crate_".to_string(),
        "dyn" => "dyn_".to_string(),
        "move" => "move_".to_string(),
        "pub" => "pub_".to_string(),
        "self" => "self_".to_string(),
        "super" => "super_".to_string(),
        "use" => "use_".to_string(),
        _ => name.to_string(),
    }
}

pub fn escape_string_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0' => out.push_str("\\0"),
            c => out.push(c),
        }
    }
    out
}

pub fn escape_char_literal(c: char) -> String {
    match c {
        '\\' => "\\\\".to_string(),
        '\'' => "\\'".to_string(),
        '\n' => "\\n".to_string(),
        '\t' => "\\t".to_string(),
        '\r' => "\\r".to_string(),
        '\0' => "\\0".to_string(),
        other => other.to_string(),
    }
}

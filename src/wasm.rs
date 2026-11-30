use crate::analyzer::analyze_code;
use crate::config::NamingStyle;
use crate::diagnostics::Language;
use crate::diff::compute_line_diff;
use crate::json::{parse_json, JsonValue};
use crate::{dump_ir_with_nodes, ffi, transpile_with_config, TranspileOptions};
use std::cell::RefCell;

thread_local! {
    static LAST_RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn store_result(json: JsonValue) -> usize {
    let bytes = json.to_json_string().into_bytes();
    let len = bytes.len();
    LAST_RESULT.with(|cell| {
        *cell.borrow_mut() = bytes;
    });
    len
}

fn err_json(msg: impl Into<String>) -> JsonValue {
    JsonValue::Object(vec![
        ("ok".into(), JsonValue::Bool(false)),
        ("error".into(), JsonValue::Str(msg.into())),
    ])
}

pub fn wasm_transpile_str(req_json: &str) -> JsonValue {
    let json = match parse_json(req_json) {
        Ok(v) => v,
        Err(e) => return err_json(format!("Invalid JSON: {}", e)),
    };
    let code = json.get_str("code").unwrap_or("");
    let from = json
        .get_str("from")
        .and_then(Language::from_str_name)
        .unwrap_or(Language::Cpp);
    let to = json
        .get_str("to")
        .and_then(Language::from_str_name)
        .unwrap_or_else(|| from.opposite());
    let mut opts = TranspileOptions::default();
    if let Some(s) = json.get_str("cpp_std") {
        opts.cpp_std = s.to_string();
    }
    if let Some(ss) = json.get_bool("strict_safe") {
        opts.strict_safe_rust = ss;
    }
    if let Some(c) = json.get_bool("preserve_comments") {
        opts.emit_header_comment = c;
    }
    if let Some(ns) = json.get_str("naming_style").and_then(NamingStyle::from_str_name) {
        opts.naming_style = ns;
    }

    match transpile_with_config(code, from, to, &opts) {
        Ok(res) => {
            let quality = analyze_code(&res.code, to, opts.strict_safe_rust);
            let sm = JsonValue::Array(
                res.source_map
                    .iter()
                    .map(|e| {
                        JsonValue::Object(vec![
                            ("ir_id".into(), JsonValue::Str(e.ir_id.clone())),
                            ("src_start_line".into(), JsonValue::Number(e.src_start_line as f64)),
                            ("src_end_line".into(), JsonValue::Number(e.src_end_line as f64)),
                            ("dst_start_line".into(), JsonValue::Number(e.dst_start_line as f64)),
                            ("dst_end_line".into(), JsonValue::Number(e.dst_end_line as f64)),
                        ])
                    })
                    .collect(),
            );
            let qfixes = JsonValue::Array(
                quality
                    .quick_fixes
                    .iter()
                    .map(|qf| {
                        JsonValue::Object(vec![
                            ("rule_id".into(), JsonValue::Str(qf.rule_id.clone())),
                            ("line".into(), JsonValue::Number(qf.line as f64)),
                            ("message_en".into(), JsonValue::Str(qf.message_en.clone())),
                            ("message_tr".into(), JsonValue::Str(qf.message_tr.clone())),
                        ])
                    })
                    .collect(),
            );
            JsonValue::Object(vec![
                ("ok".into(), JsonValue::Bool(true)),
                ("code".into(), JsonValue::Str(res.code)),
                (
                    "stats".into(),
                    JsonValue::Object(vec![
                        ("ir_items".into(), JsonValue::Number(res.stats.ir_items as f64)),
                    ]),
                ),
                (
                    "quality".into(),
                    JsonValue::Object(vec![
                        ("score".into(), JsonValue::Number(quality.score as f64)),
                        ("grade".into(), JsonValue::Str(quality.grade.to_string())),
                        ("summary".into(), JsonValue::Str(quality.summary)),
                        ("quick_fixes".into(), qfixes),
                    ]),
                ),
                ("source_map".into(), sm),
            ])
        }
        Err(e) => err_json(e.to_string()),
    }
}

pub fn wasm_dump_ir_str(req_json: &str) -> JsonValue {
    let json = match parse_json(req_json) {
        Ok(v) => v,
        Err(e) => return err_json(format!("Invalid JSON: {}", e)),
    };
    let code = json.get_str("code").unwrap_or("");
    let from = json
        .get_str("from")
        .and_then(Language::from_str_name)
        .unwrap_or(Language::Cpp);
    match dump_ir_with_nodes(code, from) {
        Ok((ir, _)) => JsonValue::Object(vec![
            ("ok".into(), JsonValue::Bool(true)),
            ("ir".into(), JsonValue::Str(ir)),
        ]),
        Err(e) => err_json(e.to_string()),
    }
}

pub fn wasm_diff_str(req_json: &str) -> JsonValue {
    let json = match parse_json(req_json) {
        Ok(v) => v,
        Err(e) => return err_json(format!("Invalid JSON: {}", e)),
    };
    let code = json.get_str("code").unwrap_or("");
    let from = json
        .get_str("from")
        .and_then(Language::from_str_name)
        .unwrap_or(Language::Cpp);
    let to = json
        .get_str("to")
        .and_then(Language::from_str_name)
        .unwrap_or_else(|| from.opposite());
    let opts_a = TranspileOptions::default();
    let opts_b = TranspileOptions {
        naming_style: NamingStyle::Idiomatic,
        ..TranspileOptions::default()
    };
    let left = match transpile_with_config(code, from, to, &opts_a) {
        Ok(r) => r.code,
        Err(e) => return err_json(e.to_string()),
    };
    let right = match transpile_with_config(code, from, to, &opts_b) {
        Ok(r) => r.code,
        Err(e) => return err_json(e.to_string()),
    };
    let (_, summary) = compute_line_diff(&left, &right);
    JsonValue::Object(vec![
        ("ok".into(), JsonValue::Bool(true)),
        ("left_code".into(), JsonValue::Str(left)),
        ("right_code".into(), JsonValue::Str(right)),
        ("added".into(), JsonValue::Number(summary.added as f64)),
        ("removed".into(), JsonValue::Number(summary.removed as f64)),
    ])
}

pub fn wasm_ffi_str(req_json: &str) -> JsonValue {
    let json = match parse_json(req_json) {
        Ok(v) => v,
        Err(e) => return err_json(format!("Invalid JSON: {}", e)),
    };
    let code = json.get_str("code").unwrap_or("");
    let to = json.get_str("to").unwrap_or("rust").to_ascii_lowercase();
    let res = if to == "c" || to == "h" {
        ffi::generate_c_header_from_rust(code, None)
    } else {
        ffi::generate_rust_ffi_from_cpp_header(code, None)
    };
    match res {
        Ok(out) => JsonValue::Object(vec![
            ("ok".into(), JsonValue::Bool(true)),
            ("code".into(), JsonValue::Str(out)),
        ]),
        Err(e) => err_json(e.to_string()),
    }
}

#[no_mangle]
pub extern "C" fn oxide_alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len.max(1));
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

#[no_mangle]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn oxide_dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() && len > 0 {
        unsafe {
            let _ = Vec::from_raw_parts(ptr, 0, len);
        }
    }
}

#[no_mangle]
pub extern "C" fn oxide_result_ptr() -> *const u8 {
    LAST_RESULT.with(|cell| cell.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn oxide_result_len() -> usize {
    LAST_RESULT.with(|cell| cell.borrow().len())
}

unsafe fn read_utf8_slice<'a>(ptr: *const u8, len: usize) -> &'a str {
    if ptr.is_null() || len == 0 {
        return "";
    }
    let slice = std::slice::from_raw_parts(ptr, len);
    std::str::from_utf8(slice).unwrap_or("")
}

#[no_mangle]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn oxide_transpile_json(ptr: *const u8, len: usize) -> usize {
    let s = unsafe { read_utf8_slice(ptr, len) };
    store_result(wasm_transpile_str(s))
}

#[no_mangle]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn oxide_dump_ir_json(ptr: *const u8, len: usize) -> usize {
    let s = unsafe { read_utf8_slice(ptr, len) };
    store_result(wasm_dump_ir_str(s))
}

#[no_mangle]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn oxide_diff_json(ptr: *const u8, len: usize) -> usize {
    let s = unsafe { read_utf8_slice(ptr, len) };
    store_result(wasm_diff_str(s))
}

#[no_mangle]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn oxide_ffi_json(ptr: *const u8, len: usize) -> usize {
    let s = unsafe { read_utf8_slice(ptr, len) };
    store_result(wasm_ffi_str(s))
}

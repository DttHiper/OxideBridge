use crate::analyzer::{analyze_code, analyze_project_files, QualityReport};
use crate::diagnostics::Language;
use crate::formatter::format_code;
use crate::json::{parse_json, JsonValue};
use crate::project::{
    collect_project_dir_files, collect_rust_project_dir_files, detect_project_language,
    dump_project_file_ir, dump_rust_project_file_ir, is_multifile_cpp_dir, is_multifile_rust_dir,
    transpile_cpp_project, transpile_rust_project, ProjectAnalysis, ProjectFile,
};
use crate::{dump_ir, transpile, transpile_with_options, updater, verifier, zip};
pub use crate::updater::is_newer_semver;
use std::ffi::CStr;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::raw::c_char;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::thread;

const INDEX_HTML: &str = include_str!("../ui/index.html");
const STYLES_CSS: &str = include_str!("../ui/styles.css");
const APP_JS: &str = include_str!("../ui/app.js");
const VERSION: &str = env!("CARGO_PKG_VERSION");
const MAX_BODY_BYTES: usize = 8 * 1024 * 1024;

static RESOURCE_ROOT: OnceLock<PathBuf> = OnceLock::new();

pub fn start_embedded_ephemeral(resource_dir: Option<PathBuf>) -> Result<u16, String> {
    if let Some(dir) = resource_dir {
        let _ = RESOURCE_ROOT.set(dir);
    }
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Failed to bind ephemeral port: {}", e))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Failed to read local addr: {}", e))?
        .port();

    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            thread::spawn(|| {
                handle_connection(stream);
            });
        }
    });
    Ok(port)
}

#[no_mangle]
pub extern "C" fn oxide_bridge_start_embedded_server(resource_dir: *const c_char) -> u16 {
    let dir = if resource_dir.is_null() {
        None
    } else {
        unsafe { CStr::from_ptr(resource_dir) }
            .to_str()
            .ok()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
    };
    start_embedded_ephemeral(dir).unwrap_or(0)
}

fn resolve_read_path(rel: &Path) -> PathBuf {
    if rel.exists() {
        return rel.to_path_buf();
    }
    if let Some(res_root) = RESOURCE_ROOT.get() {
        let candidate = res_root.join(rel);
        if candidate.exists() {
            return candidate;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            let candidate = exe_dir.join(rel);
            if candidate.exists() {
                return candidate;
            }
        }
    }
    rel.to_path_buf()
}

fn resolve_write_dir(rel: &Path) -> PathBuf {
    let cwd_is_root = std::env::current_dir()
        .is_ok_and(|p| p == Path::new("/") || p.parent().is_none());
    if !cwd_is_root {
        return rel.to_path_buf();
    }
    if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        return PathBuf::from(home)
            .join("Desktop")
            .join("OxideBridgeOutput")
            .join(rel);
    }
    std::env::temp_dir().join("OxideBridgeOutput").join(rel)
}

pub fn run_server(host: &str, port: u16, open_browser: bool) -> Result<(), String> {
    let addr = format!("{}:{}", host, port);
    let listener = TcpListener::bind(&addr)
        .map_err(|e| format!("Failed to bind {}: {}", addr, e))?;
    let url = format!("http://{}", addr);
    println!("OxideBridge UI listening on {}", url);
    println!("Press Ctrl+C to stop.");

    if open_browser {
        open_url(&url);
    }

    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                thread::spawn(|| {
                    handle_connection(s);
                });
            }
            Err(e) => {
                eprintln!("Accept error: {}", e);
            }
        }
    }
    Ok(())
}

pub fn open_url(url: &str) {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    }
}

fn handle_connection(mut stream: TcpStream) {
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    let mut header_end: Option<usize> = None;

    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if header_end.is_none() {
                    if let Some(pos) = find_header_end(&buf) {
                        header_end = Some(pos);
                        let content_len = parse_content_length(&buf[..pos]);
                        if content_len > MAX_BODY_BYTES {
                            let resp = json_response(
                                413,
                                err_json("Request body exceeds 8 MB limit"),
                            );
                            let _ = stream.write_all(&resp);
                            return;
                        }
                        if buf.len() >= pos + content_len {
                            break;
                        }
                    }
                } else if let Some(pos) = header_end {
                    let content_len = parse_content_length(&buf[..pos]);
                    if buf.len() >= pos + content_len {
                        break;
                    }
                }
                if buf.len() > MAX_BODY_BYTES + 65536 {
                    break;
                }
            }
            Err(_) => return,
        }
    }

    let response = handle_request_bytes(&buf);
    let _ = stream.write_all(&response);
    let _ = stream.flush();
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|i| i + 4)
}

fn parse_content_length(headers: &[u8]) -> usize {
    let text = String::from_utf8_lossy(headers);
    for line in text.lines() {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                if let Ok(n) = v.trim().parse::<usize>() {
                    return n;
                }
            }
        }
    }
    0
}

/// Processes a raw HTTP/1.1 request and returns a raw HTTP/1.1 response.
pub fn handle_request_bytes(raw: &[u8]) -> Vec<u8> {
    let header_end = match find_header_end(raw) {
        Some(pos) => pos,
        None => return json_response(400, err_json("Malformed HTTP request")),
    };
    let head_str = String::from_utf8_lossy(&raw[..header_end]);
    let first_line = head_str.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let content_len = parse_content_length(&raw[..header_end]);
    let body_end = if content_len > 0 {
        (header_end + content_len).min(raw.len())
    } else {
        raw.len()
    };
    let body = &raw[header_end..body_end];

    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") => {
            http_response(200, "text/html; charset=utf-8", INDEX_HTML.as_bytes())
        }
        ("GET", "/styles.css") => {
            http_response(200, "text/css; charset=utf-8", STYLES_CSS.as_bytes())
        }
        ("GET", "/app.js") => {
            http_response(200, "application/javascript; charset=utf-8", APP_JS.as_bytes())
        }
        ("GET", "/api/health") => {
            let obj = JsonValue::Object(vec![
                ("status".into(), JsonValue::Str("ok".into())),
                ("version".into(), JsonValue::Str(VERSION.into())),
            ]);
            json_response(200, obj)
        }
        ("GET", "/api/check-update") => handle_check_update(),
        ("POST", "/api/install-update") => handle_install_update(body),
        ("GET", "/api/update-status") => handle_update_status(),
        ("GET", "/api/examples") => handle_list_examples(),
        ("GET", "/api/example") => handle_get_example(query),
        ("GET", "/api/project-examples") => handle_list_project_examples(),
        ("GET", "/api/project-example") => handle_get_project_example(query),
        ("POST", "/api/transpile") => handle_transpile(body),
        ("POST", "/api/verify") => handle_verify(body),
        ("POST", "/api/format") => handle_format(body),
        ("POST", "/api/transpile-project") => handle_transpile_project(body),
        ("POST", "/api/verify-project") => handle_verify_project(body),
        ("POST", "/api/export-zip") => handle_export_zip(body),
        ("POST", "/api/dump-ir") => handle_dump_ir(body),
        ("POST", "/api/batch") => handle_batch(body),
        ("POST", "/api/pick-folder") => handle_pick_folder(body),
        ("POST", "/api/load-project-dir") => handle_load_project_dir(body),
        _ => json_response(404, err_json("Not found")),
    }
}

fn handle_list_examples() -> Vec<u8> {
    let mut items = Vec::new();
    collect_examples("examples/cpp_to_rust", "cpp", "rust", &mut items);
    collect_examples("examples/cpp_stress_tests", "cpp", "rust", &mut items);
    collect_examples("examples/cpp_stress_tests_v2", "cpp", "rust", &mut items);
    collect_examples("examples/cpp_stress_tests_v3", "cpp", "rust", &mut items);
    collect_examples("examples/cpp_edge_cases", "cpp", "rust", &mut items);
    collect_examples("examples/cpp_advanced_stdlib", "cpp", "rust", &mut items);
    collect_examples("examples/rust_to_cpp", "rust", "cpp", &mut items);
    collect_examples("examples/rust_edge_cases", "rust", "cpp", &mut items);
    collect_examples("examples/rust_advanced_stdlib", "rust", "cpp", &mut items);
    collect_examples("examples/rust_stress_tests", "rust", "cpp", &mut items);
    let obj = JsonValue::Object(vec![
        ("ok".into(), JsonValue::Bool(true)),
        ("examples".into(), JsonValue::Array(items)),
    ]);
    json_response(200, obj)
}

fn collect_examples(dir: &str, from: &str, to: &str, out: &mut Vec<JsonValue>) {
    let resolved_dir = resolve_read_path(Path::new(dir));
    let Ok(rd) = fs::read_dir(&resolved_dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|x| x.path())).collect();
    paths.sort();
    for p in paths {
        if !p.is_file() {
            continue;
        }
        let name = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let rel = format!("{}/{}", dir.trim_end_matches('/'), name);
        out.push(JsonValue::Object(vec![
            ("name".into(), JsonValue::Str(name)),
            ("path".into(), JsonValue::Str(rel)),
            ("from".into(), JsonValue::Str(from.into())),
            ("to".into(), JsonValue::Str(to.into())),
        ]));
    }
}

fn handle_get_example(query: &str) -> Vec<u8> {
    let rel = match query_param(query, "path") {
        Some(p) => p,
        None => return json_response(400, err_json("Missing 'path' query parameter")),
    };
    let Some(safe_path) = sanitize_relative_path(&rel) else {
        return json_response(403, err_json("Invalid or unsafe path"));
    };
    let actual_path = resolve_read_path(&safe_path);
    let code = match fs::read_to_string(&actual_path) {
        Ok(c) => c,
        Err(e) => return json_response(404, err_json(format!("Cannot read file: {}", e))),
    };
    let from = safe_path
        .extension()
        .and_then(|e| e.to_str())
        .and_then(Language::from_extension)
        .unwrap_or(Language::Cpp);
    let to = from.opposite();
    let name = safe_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();

    let obj = JsonValue::Object(vec![
        ("ok".into(), JsonValue::Bool(true)),
        ("name".into(), JsonValue::Str(name)),
        ("from".into(), JsonValue::Str(lang_key(from).into())),
        ("to".into(), JsonValue::Str(lang_key(to).into())),
        ("code".into(), JsonValue::Str(code)),
    ]);
    json_response(200, obj)
}

fn quality_to_json(q: &QualityReport) -> JsonValue {
    JsonValue::Object(vec![
        ("score".into(), JsonValue::Number(q.score as f64)),
        ("grade".into(), JsonValue::Str(q.grade.to_string())),
        ("kind".into(), JsonValue::Str(q.kind.to_string())),
        ("unsafe_blocks".into(), JsonValue::Number(q.unsafe_blocks as f64)),
        ("raw_pointers".into(), JsonValue::Number(q.raw_pointers as f64)),
        ("clone_calls".into(), JsonValue::Number(q.clone_calls as f64)),
        ("raw_allocs".into(), JsonValue::Number(q.raw_allocs as f64)),
        ("modern_constructs".into(), JsonValue::Number(q.modern_constructs as f64)),
        ("summary".into(), JsonValue::Str(q.summary.clone())),
        (
            "warnings".into(),
            JsonValue::Array(q.warnings.iter().map(|w| JsonValue::Str(w.clone())).collect()),
        ),
    ])
}

fn verify_to_json(rep: &verifier::VerifyReport) -> JsonValue {
    let mut fields = vec![
        ("success".into(), JsonValue::Bool(rep.success)),
        ("orig_stdout".into(), JsonValue::Str(rep.orig_stdout.clone())),
        ("target_stdout".into(), JsonValue::Str(rep.target_stdout.clone())),
        ("orig_compile_ms".into(), JsonValue::Number(rep.orig_compile_ms as f64)),
        ("target_compile_ms".into(), JsonValue::Number(rep.target_compile_ms as f64)),
        ("orig_run_us".into(), JsonValue::Number(rep.orig_run_us as f64)),
        ("target_run_us".into(), JsonValue::Number(rep.target_run_us as f64)),
        ("orig_bin_bytes".into(), JsonValue::Number(rep.orig_bin_bytes as f64)),
        ("target_bin_bytes".into(), JsonValue::Number(rep.target_bin_bytes as f64)),
    ];
    fields.push((
        "error".into(),
        match &rep.error {
            Some(e) => JsonValue::Str(e.clone()),
            None => JsonValue::Null,
        },
    ));
    JsonValue::Object(fields)
}

fn handle_transpile(body: &[u8]) -> Vec<u8> {
    let json = match parse_body_json(body) {
        Ok(v) => v,
        Err(resp) => return resp,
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
    let cpp_std = json.get_str("cpp_std").unwrap_or("c++20");
    let emit_comments = json.get_bool("preserve_comments").unwrap_or(true);
    let auto_format = json.get_bool("auto_format").unwrap_or(false);
    let strict_safe = json.get_bool("strict_safe").unwrap_or(false);

    match transpile_with_options(code, from, to, cpp_std, emit_comments) {
        Ok(res) => {
            let (final_code, formatted, format_tool) = if auto_format {
                let fmt = format_code(&res.code, to);
                (fmt.code, fmt.formatted, fmt.tool)
            } else {
                (res.code, false, "")
            };
            let quality = analyze_code(&final_code, to, strict_safe);
            let stats = JsonValue::Object(vec![
                ("parse_us".into(), JsonValue::Number(res.stats.parse_us as f64)),
                ("pass_us".into(), JsonValue::Number(res.stats.pass_us as f64)),
                ("codegen_us".into(), JsonValue::Number(res.stats.codegen_us as f64)),
                ("total_us".into(), JsonValue::Number(res.stats.total_us as f64)),
                ("ir_items".into(), JsonValue::Number(res.stats.ir_items as f64)),
            ]);
            json_response(
                200,
                JsonValue::Object(vec![
                    ("ok".into(), JsonValue::Bool(true)),
                    ("code".into(), JsonValue::Str(final_code)),
                    ("formatted".into(), JsonValue::Bool(formatted)),
                    ("format_tool".into(), JsonValue::Str(format_tool.to_string())),
                    ("stats".into(), stats),
                    ("quality".into(), quality_to_json(&quality)),
                ]),
            )
        }
        Err(e) => json_response(200, err_json(e.to_string())),
    }
}

fn handle_verify(body: &[u8]) -> Vec<u8> {
    let json = match parse_body_json(body) {
        Ok(v) => v,
        Err(resp) => return resp,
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
    let cpp_std = json.get_str("cpp_std").unwrap_or("c++20");
    let emit_comments = json.get_bool("preserve_comments").unwrap_or(true);
    let strict_safe = json.get_bool("strict_safe").unwrap_or(false);

    let res = match transpile_with_options(code, from, to, cpp_std, emit_comments) {
        Ok(r) => r,
        Err(e) => return json_response(200, err_json(e.to_string())),
    };

    let rep = verifier::verify_equivalence_with_std(code, from, &res.code, to, Some(cpp_std));
    let quality = analyze_code(&res.code, to, strict_safe);
    let stats = JsonValue::Object(vec![
        ("parse_us".into(), JsonValue::Number(res.stats.parse_us as f64)),
        ("pass_us".into(), JsonValue::Number(res.stats.pass_us as f64)),
        ("codegen_us".into(), JsonValue::Number(res.stats.codegen_us as f64)),
        ("total_us".into(), JsonValue::Number(res.stats.total_us as f64)),
        ("ir_items".into(), JsonValue::Number(res.stats.ir_items as f64)),
    ]);

    json_response(
        200,
        JsonValue::Object(vec![
            ("ok".into(), JsonValue::Bool(true)),
            ("transpiled_code".into(), JsonValue::Str(res.code)),
            ("stats".into(), stats),
            ("verify".into(), verify_to_json(&rep)),
            ("quality".into(), quality_to_json(&quality)),
        ]),
    )
}

fn handle_format(body: &[u8]) -> Vec<u8> {
    let json = match parse_body_json(body) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let code = json.get_str("code").unwrap_or("");
    let lang = json
        .get_str("lang")
        .and_then(Language::from_str_name)
        .unwrap_or(Language::Rust);
    let fmt = format_code(code, lang);
    json_response(
        200,
        JsonValue::Object(vec![
            ("ok".into(), JsonValue::Bool(true)),
            ("formatted".into(), JsonValue::Bool(fmt.formatted)),
            ("tool".into(), JsonValue::Str(fmt.tool.to_string())),
            ("code".into(), JsonValue::Str(fmt.code)),
            (
                "message".into(),
                match fmt.message {
                    Some(m) => JsonValue::Str(m),
                    None => JsonValue::Null,
                },
            ),
        ]),
    )
}

fn update_status_to_json(snap: &updater::UpdateStatusSnapshot) -> JsonValue {
    JsonValue::Object(vec![
        ("ok".into(), JsonValue::Bool(true)),
        ("state".into(), JsonValue::Str(snap.state.clone())),
        ("progress".into(), JsonValue::Number(snap.progress as f64)),
        (
            "downloaded_bytes".into(),
            JsonValue::Number(snap.downloaded_bytes as f64),
        ),
        (
            "total_bytes".into(),
            JsonValue::Number(snap.total_bytes as f64),
        ),
        ("version".into(), JsonValue::Str(snap.version.clone())),
        ("message".into(), JsonValue::Str(snap.message.clone())),
        (
            "error".into(),
            match &snap.error {
                Some(e) => JsonValue::Str(e.clone()),
                None => JsonValue::Null,
            },
        ),
        (
            "installer_path".into(),
            match &snap.installer_path {
                Some(p) => JsonValue::Str(p.clone()),
                None => JsonValue::Null,
            },
        ),
    ])
}

fn handle_check_update() -> Vec<u8> {
    match updater::check_latest_release(VERSION) {
        Ok(info) => json_response(
            200,
            JsonValue::Object(vec![
                ("ok".into(), JsonValue::Bool(true)),
                ("current".into(), JsonValue::Str(info.current)),
                ("latest".into(), JsonValue::Str(info.latest)),
                ("update_available".into(), JsonValue::Bool(info.update_available)),
                ("name".into(), JsonValue::Str(info.name)),
                ("notes".into(), JsonValue::Str(info.notes)),
                ("published_at".into(), JsonValue::Str(info.published_at)),
                ("url".into(), JsonValue::Str(info.url)),
                (
                    "asset_name".into(),
                    match info.asset_name {
                        Some(n) => JsonValue::Str(n),
                        None => JsonValue::Null,
                    },
                ),
                (
                    "download_url".into(),
                    match info.download_url {
                        Some(u) => JsonValue::Str(u),
                        None => JsonValue::Null,
                    },
                ),
                ("asset_size".into(), JsonValue::Number(info.asset_size as f64)),
                (
                    "can_direct_install".into(),
                    JsonValue::Bool(info.can_direct_install),
                ),
                ("install_mode".into(), JsonValue::Str(info.install_mode)),
            ]),
        ),
        Err(e) => json_response(
            200,
            JsonValue::Object(vec![
                ("ok".into(), JsonValue::Bool(false)),
                ("offline".into(), JsonValue::Bool(e.offline)),
                ("error".into(), JsonValue::Str(e.message)),
            ]),
        ),
    }
}

fn handle_install_update(body: &[u8]) -> Vec<u8> {
    let json = match parse_body_json(body) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let download_url = json.get_str("download_url").unwrap_or("").to_string();
    let asset_name = json.get_str("asset_name").unwrap_or("").to_string();
    let version = json.get_str("version").unwrap_or("").to_string();
    let expected_size = json
        .get_number("asset_size")
        .map(|n| if n.is_finite() && n > 0.0 { n as u64 } else { 0 })
        .unwrap_or(0);

    match updater::start_direct_install(download_url, asset_name, version, expected_size) {
        Ok(snap) => json_response(200, update_status_to_json(&snap)),
        Err(msg) => json_response(400, err_json(msg)),
    }
}

fn handle_update_status() -> Vec<u8> {
    let snap = updater::get_install_status();
    json_response(200, update_status_to_json(&snap))
}

fn handle_dump_ir(body: &[u8]) -> Vec<u8> {
    let json = match parse_body_json(body) {
        Ok(v) => v,
        Err(resp) => return resp,
    };

    let proj_files = parse_project_files(&json);
    if !proj_files.is_empty() {
        let active_path = json.get_str("active_path");
        let lang = json
            .get_str("from")
            .and_then(Language::from_str_name)
            .or_else(|| detect_project_language(&proj_files))
            .unwrap_or(Language::Cpp);
        let ir_res = match lang {
            Language::Cpp => dump_project_file_ir(&proj_files, active_path),
            Language::Rust => dump_rust_project_file_ir(&proj_files, active_path),
        };
        return match ir_res {
            Ok(ir) => json_response(
                200,
                JsonValue::Object(vec![
                    ("ok".into(), JsonValue::Bool(true)),
                    ("ir".into(), JsonValue::Str(ir)),
                ]),
            ),
            Err(e) => json_response(200, err_json(e.to_string())),
        };
    }

    let code = json.get_str("code").unwrap_or("");
    let from = json
        .get_str("from")
        .and_then(Language::from_str_name)
        .unwrap_or(Language::Cpp);

    match dump_ir(code, from) {
        Ok(ir) => json_response(
            200,
            JsonValue::Object(vec![
                ("ok".into(), JsonValue::Bool(true)),
                ("ir".into(), JsonValue::Str(ir)),
            ]),
        ),
        Err(e) => json_response(200, err_json(e.to_string())),
    }
}

fn handle_batch(body: &[u8]) -> Vec<u8> {
    let json = match parse_body_json(body) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let in_dir_str = json.get_str("input_dir").unwrap_or("");
    let out_dir_str = json.get_str("output_dir").unwrap_or("");
    let to_override = json.get_str("to").and_then(Language::from_str_name);
    let do_verify = json.get_bool("verify").unwrap_or(false);

    let Some(in_dir) = resolve_batch_path(in_dir_str, false) else {
        return json_response(403, err_json("Invalid or unsafe input_dir"));
    };
    let Some(out_dir) = resolve_batch_path(out_dir_str, true) else {
        return json_response(403, err_json("Invalid or unsafe output_dir"));
    };
    if let Err(e) = fs::create_dir_all(&out_dir) {
        return json_response(500, err_json(format!("Cannot create output_dir: {}", e)));
    }
    if !in_dir.is_dir() {
        return json_response(400, err_json(format!("Cannot read input_dir: {} is not a directory", in_dir.display())));
    }

    let cpp_std = json.get_str("cpp_std").unwrap_or("c++20");

    if to_override != Some(Language::Cpp) && is_multifile_cpp_dir(&in_dir) {
        let mut cpp_files = Vec::new();
        collect_project_dir_files(&in_dir, &in_dir, &mut cpp_files);
        let project_name = in_dir
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("oxide_project");

        let res = match transpile_cpp_project(project_name, &cpp_files) {
            Ok(r) => r,
            Err(e) => {
                return json_response(
                    200,
                    JsonValue::Object(vec![
                        ("ok".into(), JsonValue::Bool(true)),
                        ("project_mode".into(), JsonValue::Bool(true)),
                        ("total".into(), JsonValue::Number(1.0)),
                        ("passed".into(), JsonValue::Number(0.0)),
                        (
                            "results".into(),
                            JsonValue::Array(vec![batch_row(
                                project_name,
                                "Cargo.toml",
                                false,
                                0,
                                false,
                                0,
                                0,
                                Some(e.to_string()),
                            )]),
                        ),
                    ]),
                );
            }
        };

        for f in &res.files {
            let dest = out_dir.join(f.path.trim_start_matches('/'));
            if let Some(parent) = dest.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Err(e) = fs::write(&dest, &f.content) {
                return json_response(
                    200,
                    JsonValue::Object(vec![
                        ("ok".into(), JsonValue::Bool(true)),
                        ("project_mode".into(), JsonValue::Bool(true)),
                        ("total".into(), JsonValue::Number(1.0)),
                        ("passed".into(), JsonValue::Number(0.0)),
                        (
                            "results".into(),
                            JsonValue::Array(vec![batch_row(
                                project_name,
                                &f.path,
                                false,
                                res.total_us,
                                false,
                                0,
                                0,
                                Some(e.to_string()),
                            )]),
                        ),
                    ]),
                );
            }
        }

        let (ok, orig_ms, target_ms, err_opt) = if do_verify {
            let rep = verifier::verify_cpp_project_equivalence_with_std(
                &cpp_files,
                &res.files,
                Some(cpp_std),
            );
            (rep.success, rep.orig_compile_ms, rep.target_compile_ms, rep.error)
        } else {
            (true, 0, 0, None)
        };

        let total = res.files.len();
        let passed = if ok { total } else { 0 };
        let results: Vec<JsonValue> = res
            .files
            .iter()
            .map(|f| {
                batch_row(
                    project_name,
                    &f.path,
                    ok,
                    res.total_us,
                    do_verify,
                    orig_ms,
                    target_ms,
                    err_opt.clone(),
                )
            })
            .collect();

        return json_response(
            200,
            JsonValue::Object(vec![
                ("ok".into(), JsonValue::Bool(true)),
                ("project_mode".into(), JsonValue::Bool(true)),
                ("total".into(), JsonValue::Number(total as f64)),
                ("passed".into(), JsonValue::Number(passed as f64)),
                ("results".into(), JsonValue::Array(results)),
            ]),
        );
    }

    if to_override != Some(Language::Rust) && is_multifile_rust_dir(&in_dir) {
        let mut rs_files = Vec::new();
        collect_rust_project_dir_files(&in_dir, &in_dir, &mut rs_files);
        let project_name = in_dir
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("oxide_project");

        let res = match transpile_rust_project(project_name, &rs_files, cpp_std, true) {
            Ok(r) => r,
            Err(e) => {
                return json_response(
                    200,
                    JsonValue::Object(vec![
                        ("ok".into(), JsonValue::Bool(true)),
                        ("project_mode".into(), JsonValue::Bool(true)),
                        ("total".into(), JsonValue::Number(1.0)),
                        ("passed".into(), JsonValue::Number(0.0)),
                        (
                            "results".into(),
                            JsonValue::Array(vec![batch_row(
                                project_name,
                                "CMakeLists.txt",
                                false,
                                0,
                                false,
                                0,
                                0,
                                Some(e.to_string()),
                            )]),
                        ),
                    ]),
                );
            }
        };

        for f in &res.files {
            let dest = out_dir.join(f.path.trim_start_matches('/'));
            if let Some(parent) = dest.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Err(e) = fs::write(&dest, &f.content) {
                return json_response(
                    200,
                    JsonValue::Object(vec![
                        ("ok".into(), JsonValue::Bool(true)),
                        ("project_mode".into(), JsonValue::Bool(true)),
                        ("total".into(), JsonValue::Number(1.0)),
                        ("passed".into(), JsonValue::Number(0.0)),
                        (
                            "results".into(),
                            JsonValue::Array(vec![batch_row(
                                project_name,
                                &f.path,
                                false,
                                res.total_us,
                                false,
                                0,
                                0,
                                Some(e.to_string()),
                            )]),
                        ),
                    ]),
                );
            }
        }

        let (ok, orig_ms, target_ms, err_opt) = if do_verify {
            let rep = verifier::verify_rust_project_equivalence(
                &rs_files,
                &res.files,
                Some(cpp_std),
            );
            (rep.success, rep.orig_compile_ms, rep.target_compile_ms, rep.error)
        } else {
            (true, 0, 0, None)
        };

        let total = res.files.len();
        let passed = if ok { total } else { 0 };
        let results: Vec<JsonValue> = res
            .files
            .iter()
            .map(|f| {
                batch_row(
                    project_name,
                    &f.path,
                    ok,
                    res.total_us,
                    do_verify,
                    orig_ms,
                    target_ms,
                    err_opt.clone(),
                )
            })
            .collect();

        return json_response(
            200,
            JsonValue::Object(vec![
                ("ok".into(), JsonValue::Bool(true)),
                ("project_mode".into(), JsonValue::Bool(true)),
                ("total".into(), JsonValue::Number(total as f64)),
                ("passed".into(), JsonValue::Number(passed as f64)),
                ("results".into(), JsonValue::Array(results)),
            ]),
        );
    }

    let mut entries: Vec<PathBuf> = match fs::read_dir(&in_dir) {
        Ok(rd) => rd.filter_map(|e| e.ok().map(|x| x.path())).collect(),
        Err(e) => return json_response(400, err_json(format!("Cannot read input_dir: {}", e))),
    };
    entries.sort();

    let mut total = 0usize;
    let mut passed = 0usize;
    let mut results = Vec::new();

    for path in entries {
        if !path.is_file() {
            continue;
        }
        let Some(from_lang) = path
            .extension()
            .and_then(|e| e.to_str())
            .and_then(Language::from_extension)
        else {
            continue;
        };
        let to_lang = to_override.unwrap_or_else(|| from_lang.opposite());
        total += 1;

        let input_file = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("out");
        let output_file = format!("{}.{}", stem, to_lang.default_extension());
        let out_path = out_dir.join(&output_file);

        let source = match fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                results.push(batch_row(&input_file, &output_file, false, 0, false, 0, 0, Some(e.to_string())));
                continue;
            }
        };

        let res = match transpile(&source, from_lang, to_lang) {
            Ok(r) => r,
            Err(e) => {
                results.push(batch_row(&input_file, &output_file, false, 0, false, 0, 0, Some(e.to_string())));
                continue;
            }
        };

        if let Err(e) = fs::write(&out_path, &res.code) {
            results.push(batch_row(&input_file, &output_file, false, res.stats.total_us, false, 0, 0, Some(e.to_string())));
            continue;
        }

        if do_verify {
            let rep = verifier::verify_equivalence(&source, from_lang, &res.code, to_lang);
            if rep.success {
                passed += 1;
            }
            results.push(batch_row(
                &input_file,
                &output_file,
                rep.success,
                res.stats.total_us,
                true,
                rep.orig_compile_ms,
                rep.target_compile_ms,
                rep.error,
            ));
        } else {
            passed += 1;
            results.push(batch_row(
                &input_file,
                &output_file,
                true,
                res.stats.total_us,
                false,
                0,
                0,
                None,
            ));
        }
    }

    json_response(
        200,
        JsonValue::Object(vec![
            ("ok".into(), JsonValue::Bool(true)),
            ("project_mode".into(), JsonValue::Bool(false)),
            ("total".into(), JsonValue::Number(total as f64)),
            ("passed".into(), JsonValue::Number(passed as f64)),
            ("results".into(), JsonValue::Array(results)),
        ]),
    )
}

#[allow(clippy::too_many_arguments)]
fn batch_row(
    input_file: &str,
    output_file: &str,
    ok: bool,
    transpile_us: u128,
    verified: bool,
    orig_ms: u128,
    target_ms: u128,
    error: Option<String>,
) -> JsonValue {
    JsonValue::Object(vec![
        ("input_file".into(), JsonValue::Str(input_file.into())),
        ("output_file".into(), JsonValue::Str(output_file.into())),
        ("ok".into(), JsonValue::Bool(ok)),
        ("transpile_us".into(), JsonValue::Number(transpile_us as f64)),
        ("verified".into(), JsonValue::Bool(verified)),
        ("orig_compile_ms".into(), JsonValue::Number(orig_ms as f64)),
        ("target_compile_ms".into(), JsonValue::Number(target_ms as f64)),
        (
            "error".into(),
            match error {
                Some(e) => JsonValue::Str(e),
                None => JsonValue::Null,
            },
        ),
    ])
}

fn parse_body_json(body: &[u8]) -> Result<JsonValue, Vec<u8>> {
    let text = std::str::from_utf8(body)
        .map_err(|_| json_response(400, err_json("Body must be valid UTF-8")))?;
    parse_json(text).map_err(|e| json_response(400, err_json(format!("Invalid JSON: {}", e))))
}

fn lang_key(lang: Language) -> &'static str {
    match lang {
        Language::Cpp => "cpp",
        Language::Rust => "rust",
    }
}

fn sanitize_relative_path(raw: &str) -> Option<PathBuf> {
    if raw.is_empty() {
        return None;
    }
    let p = Path::new(raw);
    if p.is_absolute() {
        return None;
    }
    let mut clean = PathBuf::new();
    for comp in p.components() {
        match comp {
            Component::Normal(s) => clean.push(s),
            Component::CurDir => {}
            _ => return None,
        }
    }
    if clean.as_os_str().is_empty() {
        None
    } else {
        Some(clean)
    }
}

fn resolve_batch_path(raw: &str, is_write: bool) -> Option<PathBuf> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let p = Path::new(trimmed);
    if p.is_absolute() {
        let mut clean = PathBuf::new();
        for comp in p.components() {
            match comp {
                Component::ParentDir => return None,
                Component::CurDir => {}
                c => clean.push(c.as_os_str()),
            }
        }
        if clean.as_os_str().is_empty() {
            None
        } else {
            Some(clean)
        }
    } else {
        let rel = sanitize_relative_path(trimmed)?;
        Some(if is_write {
            resolve_write_dir(&rel)
        } else {
            resolve_read_path(&rel)
        })
    }
}

fn handle_pick_folder(body: &[u8]) -> Vec<u8> {
    let (title, initial_dir) = if body.iter().all(|b| b.is_ascii_whitespace()) {
        ("Select Folder".to_string(), None)
    } else {
        match parse_body_json(body) {
            Ok(json) => {
                let title = json
                    .get_str("title")
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "Select Folder".to_string());
                let init = json
                    .get_str("initial_dir")
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .and_then(|s| resolve_batch_path(&s, false))
                    .filter(|p| p.is_dir());
                (title, init)
            }
            Err(resp) => return resp,
        }
    };

    match pick_folder_native(&title, initial_dir.as_deref()) {
        Ok(Some(path)) => json_response(
            200,
            JsonValue::Object(vec![
                ("ok".into(), JsonValue::Bool(true)),
                ("cancelled".into(), JsonValue::Bool(false)),
                ("path".into(), JsonValue::Str(path)),
            ]),
        ),
        Ok(None) => json_response(
            200,
            JsonValue::Object(vec![
                ("ok".into(), JsonValue::Bool(true)),
                ("cancelled".into(), JsonValue::Bool(true)),
            ]),
        ),
        Err(msg) => json_response(500, err_json(msg)),
    }
}

#[cfg(target_os = "macos")]
fn pick_folder_native(title: &str, initial_dir: Option<&Path>) -> Result<Option<String>, String> {
    let script = r#"
on run argv
    set p to item 1 of argv
    activate
    if (count of argv) > 1 then
        try
            return POSIX path of (choose folder with prompt p default location (POSIX file (item 2 of argv)))
        end try
    end if
    return POSIX path of (choose folder with prompt p)
end run
"#;
    let mut cmd = Command::new("osascript");
    cmd.arg("-e").arg(script).arg(title);
    if let Some(dir) = initial_dir {
        cmd.arg(dir.to_string_lossy().as_ref());
    }
    let output = cmd
        .output()
        .map_err(|e| format!("Failed to open macOS folder picker: {}", e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("-128") || stderr.to_lowercase().contains("cancel") {
            return Ok(None);
        }
        return Err(format!("Folder picker failed: {}", stderr.trim()));
    }
    let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if raw.is_empty() {
        return Ok(None);
    }
    let normalized = if raw.len() > 1 && raw.ends_with('/') {
        raw.trim_end_matches('/').to_string()
    } else {
        raw
    };
    Ok(Some(normalized))
}

#[cfg(target_os = "windows")]
fn pick_folder_native(title: &str, initial_dir: Option<&Path>) -> Result<Option<String>, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let ps_script = concat!(
        "Add-Type -AssemblyName System.Windows.Forms;",
        "$d = New-Object System.Windows.Forms.FolderBrowserDialog;",
        "$d.Description = $env:OXIDEBRIDGE_PICKER_PROMPT;",
        "$d.UseDescriptionForTitle = $true;",
        "$d.ShowNewFolderButton = $true;",
        "if ($env:OXIDEBRIDGE_PICKER_INIT -and (Test-Path $env:OXIDEBRIDGE_PICKER_INIT)) {",
        "  $d.SelectedPath = $env:OXIDEBRIDGE_PICKER_INIT;",
        "}",
        "$owner = New-Object System.Windows.Forms.Form -Property @{ TopMost = $true };",
        "if ($d.ShowDialog($owner) -eq [System.Windows.Forms.DialogResult]::OK) {",
        "  [Console]::OutputEncoding = [System.Text.Encoding]::UTF8;",
        "  Write-Output $d.SelectedPath;",
        "}",
        "$owner.Dispose();"
    );

    let mut cmd = Command::new("powershell");
    cmd.creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-STA", "-Command", ps_script])
        .env("OXIDEBRIDGE_PICKER_PROMPT", title);
    if let Some(dir) = initial_dir {
        cmd.env("OXIDEBRIDGE_PICKER_INIT", dir.as_os_str());
    } else {
        cmd.env_remove("OXIDEBRIDGE_PICKER_INIT");
    }

    let output = cmd
        .output()
        .map_err(|e| format!("Failed to open Windows folder picker: {}", e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Folder picker failed: {}", stderr.trim()));
    }
    let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if raw.is_empty() {
        Ok(None)
    } else {
        Ok(Some(raw))
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn pick_folder_native(title: &str, initial_dir: Option<&Path>) -> Result<Option<String>, String> {
    let mut zcmd = Command::new("zenity");
    zcmd.args(["--file-selection", "--directory", &format!("--title={}", title)]);
    if let Some(dir) = initial_dir {
        zcmd.arg(format!("--filename={}/", dir.display()));
    }
    if let Ok(output) = zcmd.output() {
        if output.status.success() {
            let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
            return Ok(if raw.is_empty() { None } else { Some(raw) });
        }
        return Ok(None);
    }

    let mut kcmd = Command::new("kdialog");
    kcmd.arg("--getexistingdirectory");
    if let Some(dir) = initial_dir {
        kcmd.arg(dir.as_os_str());
    } else {
        kcmd.arg(".");
    }
    kcmd.args(["--title", title]);
    if let Ok(output) = kcmd.output() {
        if output.status.success() {
            let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
            return Ok(if raw.is_empty() { None } else { Some(raw) });
        }
        return Ok(None);
    }

    Err("No native folder picker (zenity or kdialog) found".to_string())
}

fn query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(url_decode(v));
            }
        }
    }
    None
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(b) = u8::from_str_radix(hex, 16) {
                    out.push(b);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn err_json(msg: impl Into<String>) -> JsonValue {
    JsonValue::Object(vec![
        ("ok".into(), JsonValue::Bool(false)),
        ("error".into(), JsonValue::Str(msg.into())),
    ])
}

fn json_response(status: u16, val: JsonValue) -> Vec<u8> {
    let s = val.to_json_string();
    http_response(status, "application/json; charset=utf-8", s.as_bytes())
}

fn http_response(status: u16, content_type: &str, body: &[u8]) -> Vec<u8> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        413 => "Payload Too Large",
        _ => "Internal Server Error",
    };
    let header = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-cache\r\n\r\n",
        status,
        reason,
        content_type,
        body.len()
    );
    let mut out = header.into_bytes();
    out.extend_from_slice(body);
    out
}

fn handle_list_project_examples() -> Vec<u8> {
    let mut items = Vec::new();
    let examples_root = resolve_read_path(Path::new("examples"));
    if let Ok(rd) = fs::read_dir(&examples_root) {
        let mut dirs: Vec<PathBuf> = rd
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| {
                p.is_dir()
                    && p.file_name().and_then(|s| s.to_str()).is_some_and(|n| {
                        n.starts_with("cpp_multifile") || n.starts_with("rust_multifile")
                    })
            })
            .collect();
        dirs.sort();
        for d in dirs {
            let name = d
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("project")
                .to_string();
            let (from, to) = if name.starts_with("rust_multifile") {
                ("rust", "cpp")
            } else {
                ("cpp", "rust")
            };
            let rel = format!("examples/{}", name);
            items.push(JsonValue::Object(vec![
                ("name".into(), JsonValue::Str(name)),
                ("path".into(), JsonValue::Str(rel)),
                ("from".into(), JsonValue::Str(from.into())),
                ("to".into(), JsonValue::Str(to.into())),
            ]));
        }
    }
    json_response(
        200,
        JsonValue::Object(vec![
            ("ok".into(), JsonValue::Bool(true)),
            ("projects".into(), JsonValue::Array(items)),
        ]),
    )
}

fn collect_any_project_dir_files(dir: &Path) -> (Language, Vec<ProjectFile>) {
    let mut cpp_files = Vec::new();
    collect_project_dir_files(dir, dir, &mut cpp_files);
    if !cpp_files.is_empty() && !is_multifile_rust_dir(dir) {
        cpp_files.sort_by(|a, b| a.path.cmp(&b.path));
        return (Language::Cpp, cpp_files);
    }
    let mut rs_files = Vec::new();
    collect_rust_project_dir_files(dir, dir, &mut rs_files);
    if !rs_files.is_empty() {
        rs_files.sort_by(|a, b| a.path.cmp(&b.path));
        return (Language::Rust, rs_files);
    }
    cpp_files.sort_by(|a, b| a.path.cmp(&b.path));
    (Language::Cpp, cpp_files)
}

fn handle_get_project_example(query: &str) -> Vec<u8> {
    let rel = match query_param(query, "path") {
        Some(p) => p,
        None => return json_response(400, err_json("Missing 'path' query parameter")),
    };
    let Some(safe_path) = sanitize_relative_path(&rel) else {
        return json_response(403, err_json("Invalid or unsafe path"));
    };
    let actual_dir = resolve_read_path(&safe_path);
    if !actual_dir.is_dir() {
        return json_response(404, err_json("Project directory not found"));
    }
    let (from, files) = collect_any_project_dir_files(&actual_dir);
    let to = from.opposite();
    let name = safe_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("oxide_project")
        .to_string();

    json_response(
        200,
        JsonValue::Object(vec![
            ("ok".into(), JsonValue::Bool(true)),
            ("name".into(), JsonValue::Str(name)),
            ("from".into(), JsonValue::Str(lang_key(from).into())),
            ("to".into(), JsonValue::Str(lang_key(to).into())),
            ("files".into(), files_to_json(&files)),
        ]),
    )
}

fn handle_load_project_dir(body: &[u8]) -> Vec<u8> {
    let json = match parse_body_json(body) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let path_str = json.get_str("path").unwrap_or("");
    let Some(actual_dir) = resolve_batch_path(path_str, false) else {
        return json_response(403, err_json("Invalid or unsafe project directory path"));
    };
    if !actual_dir.is_dir() {
        return json_response(404, err_json("Project directory not found"));
    }
    let (from, files) = collect_any_project_dir_files(&actual_dir);
    if files.is_empty() {
        return json_response(
            200,
            err_json("No C/C++ (.h, .hpp, .cpp) or Rust (.rs) files found in selected folder"),
        );
    }
    let to = from.opposite();
    let name = actual_dir
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("oxide_project")
        .to_string();

    json_response(
        200,
        JsonValue::Object(vec![
            ("ok".into(), JsonValue::Bool(true)),
            ("name".into(), JsonValue::Str(name)),
            ("from".into(), JsonValue::Str(lang_key(from).into())),
            ("to".into(), JsonValue::Str(lang_key(to).into())),
            ("path".into(), JsonValue::Str(actual_dir.to_string_lossy().into_owned())),
            ("files".into(), files_to_json(&files)),
        ]),
    )
}

fn parse_project_files(json: &JsonValue) -> Vec<ProjectFile> {
    let Some(arr) = json.get_array("files") else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|item| {
            let path = item.get_str("path")?.to_string();
            let content = item.get_str("content").unwrap_or("").to_string();
            Some(ProjectFile { path, content })
        })
        .collect()
}

fn files_to_json(files: &[ProjectFile]) -> JsonValue {
    JsonValue::Array(
        files
            .iter()
            .map(|f| {
                JsonValue::Object(vec![
                    ("path".into(), JsonValue::Str(f.path.clone())),
                    ("content".into(), JsonValue::Str(f.content.clone())),
                ])
            })
            .collect(),
    )
}

fn analysis_to_json(a: &ProjectAnalysis) -> JsonValue {
    let includes = a
        .includes
        .iter()
        .map(|e| {
            JsonValue::Object(vec![
                ("from".into(), JsonValue::Str(e.from.clone())),
                ("to".into(), JsonValue::Str(e.to.clone())),
            ])
        })
        .collect();
    let cycles = a
        .circular_deps
        .iter()
        .map(|c| JsonValue::Array(c.iter().map(|s| JsonValue::Str(s.clone())).collect()))
        .collect();
    let guards = a
        .header_guards
        .iter()
        .map(|(f, g)| {
            JsonValue::Object(vec![
                ("file".into(), JsonValue::Str(f.clone())),
                ("guard".into(), JsonValue::Str(g.clone())),
            ])
        })
        .collect();
    let fdecls = a
        .forward_decls
        .iter()
        .map(|s| JsonValue::Str(s.clone()))
        .collect();
    let mods = a
        .modules
        .iter()
        .map(|s| JsonValue::Str(s.clone()))
        .collect();
    JsonValue::Object(vec![
        ("includes".into(), JsonValue::Array(includes)),
        ("circular_deps".into(), JsonValue::Array(cycles)),
        ("header_guards".into(), JsonValue::Array(guards)),
        ("forward_decls".into(), JsonValue::Array(fdecls)),
        ("modules".into(), JsonValue::Array(mods)),
    ])
}

fn handle_transpile_project(body: &[u8]) -> Vec<u8> {
    let json = match parse_body_json(body) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let project_name = json.get_str("project_name").unwrap_or("oxide_project");
    let files = parse_project_files(&json);
    let from = json
        .get_str("from")
        .and_then(Language::from_str_name)
        .or_else(|| detect_project_language(&files))
        .unwrap_or(Language::Cpp);
    let to = from.opposite();
    let cpp_std = json.get_str("cpp_std").unwrap_or("c++20");
    let emit_comments = json.get_bool("preserve_comments").unwrap_or(true);
    let auto_format = json.get_bool("auto_format").unwrap_or(false);
    let strict_safe = json.get_bool("strict_safe").unwrap_or(false);

    let res = match from {
        Language::Cpp => transpile_cpp_project(project_name, &files),
        Language::Rust => transpile_rust_project(project_name, &files, cpp_std, emit_comments),
    };

    match res {
        Ok(mut r) => {
            if auto_format {
                for f in &mut r.files {
                    let lower = f.path.to_ascii_lowercase();
                    if to == Language::Rust && lower.ends_with(".rs") {
                        f.content = format_code(&f.content, Language::Rust).code;
                    } else if to == Language::Cpp
                        && (lower.ends_with(".h")
                            || lower.ends_with(".hpp")
                            || lower.ends_with(".cpp"))
                    {
                        f.content = format_code(&f.content, Language::Cpp).code;
                    }
                }
            }
            let quality = analyze_project_files(&r.files, to, strict_safe);
            json_response(
                200,
                JsonValue::Object(vec![
                    ("ok".into(), JsonValue::Bool(true)),
                    ("from".into(), JsonValue::Str(lang_key(from).into())),
                    ("to".into(), JsonValue::Str(lang_key(to).into())),
                    ("files".into(), files_to_json(&r.files)),
                    ("analysis".into(), analysis_to_json(&r.analysis)),
                    ("quality".into(), quality_to_json(&quality)),
                    ("total_us".into(), JsonValue::Number(r.total_us as f64)),
                ]),
            )
        }
        Err(e) => json_response(200, err_json(e.to_string())),
    }
}

fn handle_verify_project(body: &[u8]) -> Vec<u8> {
    let json = match parse_body_json(body) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let project_name = json.get_str("project_name").unwrap_or("oxide_project");
    let files = parse_project_files(&json);
    let from = json
        .get_str("from")
        .and_then(Language::from_str_name)
        .or_else(|| detect_project_language(&files))
        .unwrap_or(Language::Cpp);
    let to = from.opposite();
    let cpp_std = json.get_str("cpp_std").unwrap_or("c++20");
    let emit_comments = json.get_bool("preserve_comments").unwrap_or(true);
    let strict_safe = json.get_bool("strict_safe").unwrap_or(false);

    let res = match from {
        Language::Cpp => transpile_cpp_project(project_name, &files),
        Language::Rust => transpile_rust_project(project_name, &files, cpp_std, emit_comments),
    };
    let res = match res {
        Ok(r) => r,
        Err(e) => return json_response(200, err_json(e.to_string())),
    };

    let rep = match from {
        Language::Cpp => {
            verifier::verify_cpp_project_equivalence_with_std(&files, &res.files, Some(cpp_std))
        }
        Language::Rust => {
            verifier::verify_rust_project_equivalence(&files, &res.files, Some(cpp_std))
        }
    };
    let quality = analyze_project_files(&res.files, to, strict_safe);
    json_response(
        200,
        JsonValue::Object(vec![
            ("ok".into(), JsonValue::Bool(true)),
            ("from".into(), JsonValue::Str(lang_key(from).into())),
            ("to".into(), JsonValue::Str(lang_key(to).into())),
            ("files".into(), files_to_json(&res.files)),
            ("analysis".into(), analysis_to_json(&res.analysis)),
            ("verify".into(), verify_to_json(&rep)),
            ("quality".into(), quality_to_json(&quality)),
        ]),
    )
}

fn handle_export_zip(body: &[u8]) -> Vec<u8> {
    let json = match parse_body_json(body) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let project_name = json.get_str("project_name").unwrap_or("oxide_project");
    let safe_name: String = project_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
        .collect();
    let filename = format!(
        "{}.zip",
        if safe_name.is_empty() { "oxide_project" } else { &safe_name }
    );
    let files = parse_project_files(&json);
    let zip_bytes = zip::build_zip(&files);

    if json.get_bool("base64").unwrap_or(false) {
        let b64 = zip::encode_base64(&zip_bytes);
        return json_response(
            200,
            JsonValue::Object(vec![
                ("ok".into(), JsonValue::Bool(true)),
                ("filename".into(), JsonValue::Str(filename)),
                ("base64".into(), JsonValue::Str(b64)),
            ]),
        );
    }

    let header = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\nContent-Disposition: attachment; filename=\"{}\"\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-cache\r\n\r\n",
        filename,
        zip_bytes.len()
    );
    let mut out = header.into_bytes();
    out.extend_from_slice(&zip_bytes);
    out
}

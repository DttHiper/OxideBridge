use oxide_bridge::audit::{audit_path, format_audit_table};
use oxide_bridge::auto_heal::verify_with_auto_heal;
use oxide_bridge::build_meta::{discover_build_context, parse_cmake_lists, parse_compile_commands};
use oxide_bridge::diagnostics::Language;
use oxide_bridge::git_diff::select_git_diff_files;
use oxide_bridge::hybrid::generate_hybrid_project;
use oxide_bridge::json::{parse_json, JsonValue};
use oxide_bridge::project::{collect_project_dir_files, ProjectFile};
use oxide_bridge::{server, transpile, transpile_with_config, verifier, TranspileOptions};
use std::fs;
use std::path::Path;
use std::process::Command;

fn split_http(raw: &[u8]) -> (String, String) {
    let text = String::from_utf8(raw.to_vec()).expect("UTF-8 HTTP");
    let (h, b) = text.split_once("\r\n\r\n").expect("HTTP sep");
    (h.to_string(), b.to_string())
}

fn http_get(path: &str) -> (String, String) {
    let req = format!("GET {} HTTP/1.1\r\nHost: localhost\r\n\r\n", path);
    split_http(&server::handle_request_bytes(req.as_bytes()))
}

fn http_post(path: &str, body: &str) -> (String, String) {
    let req = format!(
        "POST {} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        path,
        body.len(),
        body
    );
    split_http(&server::handle_request_bytes(req.as_bytes()))
}

#[test]
fn test_v1_4_exceptions_to_result_e2e() {
    let cpp = fs::read_to_string("examples/v1_4_features/01_exceptions_to_result.cpp").unwrap();
    let res = transpile(&cpp, Language::Cpp, Language::Rust).expect("transpile failed");
    assert!(res.code.contains("enum OxideError"), "Missing OxideError:\n{}", res.code);
    assert!(res.code.contains("Result<i32, OxideError>"), "Missing Result return:\n{}", res.code);
    assert!(res.code.contains("parse_port(raw)?"), "Missing ? propagation:\n{}", res.code);
    assert!(res.code.contains("OxideError::InvalidArgument"), "Missing InvalidArgument arm:\n{}", res.code);

    let rep = verifier::verify_equivalence(&cpp, Language::Cpp, &res.code, Language::Rust);
    assert!(rep.success, "Exceptions E2E failed:\n{}\n{}", res.code, rep.error.unwrap_or_default());
}

#[test]
fn test_v1_4_result_to_cpp_exceptions_e2e() {
    let rs = fs::read_to_string("examples/v1_4_features/03_result_to_cpp_exceptions.rs").unwrap();

    // Default mode keeps OxideResult
    let default_cpp = transpile(&rs, Language::Rust, Language::Cpp).unwrap();
    assert!(default_cpp.code.contains("OxideResult<"));

    // Opt-in C++ exceptions mode
    let opts = TranspileOptions {
        cpp_exceptions: true,
        ..Default::default()
    };
    let exc_cpp = transpile_with_config(&rs, Language::Rust, Language::Cpp, &opts).unwrap();
    assert!(exc_cpp.code.contains("throw std::runtime_error"), "Missing throw:\n{}", exc_cpp.code);
    assert!(exc_cpp.code.contains("try {"), "Missing try:\n{}", exc_cpp.code);
    assert!(exc_cpp.code.contains("catch (const std::exception&"), "Missing catch:\n{}", exc_cpp.code);

    let rep = verifier::verify_equivalence(&rs, Language::Rust, &exc_cpp.code, Language::Cpp);
    assert!(rep.success, "Rust->C++ exceptions E2E failed:\n{}\n{}", exc_cpp.code, rep.error.unwrap_or_default());
}

#[test]
fn test_v1_4_zero_copy_views_and_cow_e2e() {
    let cpp = fs::read_to_string("examples/v1_4_features/02_zero_copy_views.cpp").unwrap();
    let res = transpile(&cpp, Language::Cpp, Language::Rust).expect("transpile failed");
    assert!(res.code.contains("&[i32]"), "Expected &[i32] slice:\n{}", res.code);
    assert!(res.code.contains("pick_longer<'a>(a: &'a str, b: &'a str) -> &'a str"), "Expected 'a lifetime:\n{}", res.code);
    assert!(res.code.contains("Cow<'a, str>"), "Expected Cow<'a, str>:\n{}", res.code);

    let rep = verifier::verify_equivalence(&cpp, Language::Cpp, &res.code, Language::Rust);
    assert!(rep.success, "Zero-copy E2E failed:\n{}\n{}", res.code, rep.error.unwrap_or_default());
}

#[test]
fn test_v1_4_cmake_and_compile_commands_preproc() {
    let proj_dir = Path::new("examples/v1_4_features/cmake_project");
    let cmake_src = fs::read_to_string(proj_dir.join("CMakeLists.txt")).unwrap();
    let cc_src = fs::read_to_string(proj_dir.join("compile_commands.json")).unwrap();

    let cmake_ctx = parse_cmake_lists(&cmake_src, proj_dir);
    assert_eq!(cmake_ctx.defines.get("APP_MULTIPLIER"), Some(&Some("3".to_string())));
    assert!(!cmake_ctx.include_dirs.is_empty());

    let cc_ctx = parse_compile_commands(&cc_src, proj_dir).unwrap();
    assert_eq!(cc_ctx.defines.get("ENABLE_BANNER"), Some(&Some("1".to_string())));

    let main_path = proj_dir.join("main.cpp");
    let bctx = discover_build_context(&main_path);
    let mut opts = TranspileOptions::default();
    opts.preproc_defines = bctx.defines_for_file(&main_path);
    opts.include_dirs = bctx.includes_for_file(&main_path);

    let cpp_src = fs::read_to_string(&main_path).unwrap();
    let res = transpile_with_config(&cpp_src, Language::Cpp, Language::Rust, &opts).unwrap();
    assert!(res.code.contains("OxideCMake"), "Expected APP_TAG expansion:\n{}", res.code);

    let vopts = verifier::VerifyOptions {
        cpp_std: Some("c++20".to_string()),
        cpp_defines: opts.preproc_defines.clone(),
        cpp_include_dirs: opts.include_dirs.clone(),
        ..Default::default()
    };
    let rep = verifier::verify_equivalence_with_options(
        &cpp_src,
        Language::Cpp,
        &res.code,
        Language::Rust,
        &vopts,
    );
    assert!(rep.success, "CMake/compile_commands E2E failed: {:?}", rep.error);
}

#[test]
fn test_v1_4_auto_heal_loop() {
    let cpp = "#include <iostream>\nint main() { int x = 10; x += 5; std::cout << x << \"\\n\"; return 0; }";
    // Intentionally broken Rust missing `mut`
    let broken_rs = "fn main() {\n    let x: i32 = 10;\n    x += 5;\n    println!(\"{}\", x);\n}\n";
    let vopts = verifier::VerifyOptions::default();
    let heal = verify_with_auto_heal(cpp, Language::Cpp, broken_rs, Language::Rust, &vopts, 3);
    assert!(heal.healed, "Expected auto-heal to succeed: {:?}", heal.report.error);
    assert!(heal.report.success);
    assert!(!heal.actions.is_empty());
    assert_eq!(heal.actions[0].rule_id, "missing-mut");
}

#[test]
fn test_v1_4_audit_cli_and_api() {
    let rep = audit_path(Path::new("examples/cpp_stress_tests"), &[]).unwrap();
    assert_eq!(rep.total_files, 5);
    assert!(rep.avg_score < 100);
    let table = format_audit_table(&rep);
    assert!(table.contains("OxideBridge Migration Audit"));

    let payload = JsonValue::Object(vec![
        ("path".into(), JsonValue::Str("examples/cpp_stress_tests".into())),
    ])
    .to_json_string();
    let (h, b) = http_post("/api/audit", &payload);
    assert!(h.contains("200 OK"));
    let parsed = parse_json(&b).unwrap();
    assert_eq!(parsed.get_bool("ok"), Some(true));
    assert_eq!(parsed.get("total_files"), Some(&JsonValue::Number(5.0)));
}

#[test]
fn test_v1_4_hybrid_project_generation() {
    let dir = Path::new("examples/v1_4_features/hybrid_calc");
    let mut files: Vec<ProjectFile> = Vec::new();
    collect_project_dir_files(dir, dir, &mut files);
    let res = generate_hybrid_project(
        "hybrid_calc",
        &files,
        &["math_core".to_string()],
        &TranspileOptions::default(),
    )
    .expect("hybrid generation failed");

    assert!(res.converted_modules.contains(&"math_core".to_string()));
    assert!(res.kept_cpp_files.iter().any(|p| p.ends_with("main.cpp")));
    assert!(res.exported_symbols.contains(&"add_scaled".to_string()));
    assert!(res.files.iter().any(|f| f.path == "rust_bridge/Cargo.toml"));
    assert!(res.files.iter().any(|f| f.path == "include/oxide_hybrid_bridge.h"));
    assert!(res.files.iter().any(|f| f.path == "CMakeLists.txt"));
    let bridge_h = res
        .files
        .iter()
        .find(|f| f.path == "include/oxide_hybrid_bridge.h")
        .unwrap();
    assert!(bridge_h.content.contains("int32_t add_scaled("));
}

#[test]
fn test_v1_4_git_diff_incremental_and_error() {
    // 1. Non-git directory returns graceful error
    let non_git = std::env::temp_dir().join(format!("oxide_nongit_{}", std::process::id()));
    let _ = fs::remove_dir_all(&non_git);
    fs::create_dir_all(&non_git).unwrap();
    let err = select_git_diff_files(&non_git, None).unwrap_err();
    assert!(err.contains("Not a git repository") || err.contains("git"));
    let _ = fs::remove_dir_all(&non_git);

    // 2. Temp git repo with header dependency propagation
    let repo = std::env::temp_dir().join(format!("oxide_gitdiff_{}", std::process::id()));
    let _ = fs::remove_dir_all(&repo);
    fs::create_dir_all(&repo).unwrap();

    assert!(Command::new("git").arg("-C").arg(&repo).arg("init").output().unwrap().status.success());
    let _ = Command::new("git").arg("-C").arg(&repo).args(["config", "user.email", "ci@oxide.dev"]).output();
    let _ = Command::new("git").arg("-C").arg(&repo).args(["config", "user.name", "Oxide CI"]).output();

    fs::write(repo.join("common.h"), "#pragma once\nint val() { return 1; }\n").unwrap();
    fs::write(repo.join("a.cpp"), "#include \"common.h\"\nint fa() { return val(); }\n").unwrap();
    fs::write(repo.join("b.cpp"), "int fb() { return 2; }\n").unwrap();

    assert!(Command::new("git").arg("-C").arg(&repo).args(["add", "."]).output().unwrap().status.success());
    assert!(Command::new("git").arg("-C").arg(&repo).args(["commit", "-m", "init"]).output().unwrap().status.success());

    // Modify common.h only -> a.cpp should be selected as dependent, b.cpp should NOT
    fs::write(repo.join("common.h"), "#pragma once\nint val() { return 42; }\n").unwrap();
    let sel = select_git_diff_files(&repo, None).unwrap();
    let names: Vec<String> = sel
        .all_selected
        .iter()
        .filter_map(|p| p.file_name().and_then(|s| s.to_str()).map(str::to_string))
        .collect();
    assert!(names.contains(&"common.h".to_string()));
    assert!(names.contains(&"a.cpp".to_string()));
    assert!(!names.contains(&"b.cpp".to_string()));

    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn test_v1_4_explain_and_benchmark_http_api() {
    let cpp = fs::read_to_string("examples/v1_4_features/02_zero_copy_views.cpp").unwrap();
    let tr_payload = JsonValue::Object(vec![
        ("code".into(), JsonValue::Str(cpp)),
        ("from".into(), JsonValue::Str("cpp".into())),
        ("to".into(), JsonValue::Str("rust".into())),
    ])
    .to_json_string();
    let (h, b) = http_post("/api/transpile", &tr_payload);
    assert!(h.contains("200 OK"));
    let tr = parse_json(&b).unwrap();
    let exps = tr.get_array("explanations").expect("explanations array");
    assert!(!exps.is_empty());
    assert!(exps.iter().any(|e| e.get_str("category") == Some("zero_copy")));
    assert!(exps[0].get_str("reason_tr").is_some());
    assert!(exps[0].get_str("reason_en").is_some());

    let (h, b) = http_get("/api/examples");
    assert!(h.contains("200 OK"));
    let ex_list = parse_json(&b).unwrap();
    let cats = ex_list.get_array("categories").expect("categories array");
    assert!(cats.iter().any(|c| c.get_str("id") == Some("v1_4")));
    let flat = ex_list.get_array("examples").expect("examples array");
    assert!(flat.len() <= 20, "Examples list should stay curated, got {}", flat.len());
    assert!(!cats.iter().any(|c| c.get_str("id") == Some("stress_v1")));
    let cpp_cnt = flat.iter().filter(|e| e.get_str("from") == Some("cpp")).count();
    let rs_cnt = flat.iter().filter(|e| e.get_str("from") == Some("rust")).count();
    assert_eq!(cpp_cnt, rs_cnt, "C++ and Rust curated example counts must match ({} vs {})", cpp_cnt, rs_cnt);

    let bench_payload = JsonValue::Object(vec![
        ("path".into(), JsonValue::Str("examples/v1_4_features/01_exceptions_to_result.cpp".into())),
        ("kind".into(), JsonValue::Str("single".into())),
        ("cpp_std".into(), JsonValue::Str("c++20".into())),
    ])
    .to_json_string();
    let (h, b) = http_post("/api/benchmark", &bench_payload);
    assert!(h.contains("200 OK"));
    let bench = parse_json(&b).unwrap();
    assert_eq!(bench.get_bool("ok"), Some(true));
    assert_eq!(bench.get_bool("verified"), Some(true));
    assert!(bench.get_number("cpp_bin_kb").unwrap_or(0.0) > 0.0);
    assert!(bench.get_number("rust_bin_kb").unwrap_or(0.0) > 0.0);
}

#[test]
fn test_v1_4_1_sourcemap_statement_alignment_and_ui_sanity() {
    let rs_src = fs::read_to_string("examples/rust_to_cpp/01_basics_and_math.rs").unwrap();
    let res = transpile_with_config(
        &rs_src,
        Language::Rust,
        Language::Cpp,
        &TranspileOptions::default(),
    )
    .unwrap();

    let src_lines: Vec<&str> = rs_src.lines().collect();
    let dst_lines: Vec<&str> = res.code.lines().collect();

    let src_y_line = src_lines
        .iter()
        .position(|l| l.contains("let y: i32 = 27;"))
        .unwrap()
        + 1;
    let dst_y_line = dst_lines
        .iter()
        .position(|l| l.contains("int32_t y = 27;"))
        .unwrap()
        + 1;

    let mapped_y = res
        .source_map
        .iter()
        .filter(|m| m.kind == "stmt" && m.src_start_line == src_y_line)
        .min_by_key(|m| m.src_end_line - m.src_start_line)
        .expect("stmt mapping for let y: i32 = 27;");
    assert_eq!(
        mapped_y.dst_start_line, dst_y_line,
        "Expected line {} (`let y: i32 = 27;`) to map to line {} (`int32_t y = 27;`), got {}",
        src_y_line, dst_y_line, mapped_y.dst_start_line
    );

    let app_js = fs::read_to_string("ui/app.js").unwrap();
    let index_html = fs::read_to_string("ui/index.html").unwrap();
    assert!(
        !app_js.contains("pickFolderPath"),
        "ui/app.js must not call undefined pickFolderPath"
    );
    assert!(
        !app_js.contains(", true);"),
        "ui/app.js must pass \"err\" instead of boolean true to toast()"
    );
    assert!(index_html.contains("id=\"audit-pick-btn\""));
    assert!(app_js.contains("openAuditFolderPicker"));
    assert!(
        !app_js.contains("state.mode === \"multifile\""),
        "ui/app.js must check state.mode === \"project\", not \"multifile\""
    );
}

#[test]
fn test_v1_4_4_diff_api_and_multifile_mode() {
    let cpp_camel = "int calcValue(int myInput) { return myInput + 1; }\nint main() { return calcValue(4); }\n";
    let payload = JsonValue::Object(vec![
        ("code".into(), JsonValue::Str(cpp_camel.into())),
        ("from".into(), JsonValue::Str("cpp".into())),
        ("to".into(), JsonValue::Str("rust".into())),
        (
            "config_a".into(),
            JsonValue::Object(vec![
                ("cpp_std".into(), JsonValue::Str("c++20".into())),
                ("naming_style".into(), JsonValue::Str("preserve".into())),
                ("strict_safe".into(), JsonValue::Bool(false)),
            ]),
        ),
        (
            "config_b".into(),
            JsonValue::Object(vec![
                ("cpp_std".into(), JsonValue::Str("c++20".into())),
                ("naming_style".into(), JsonValue::Str("idiomatic".into())),
                ("strict_safe".into(), JsonValue::Bool(true)),
            ]),
        ),
    ])
    .to_json_string();
    let (h, b) = http_post("/api/diff", &payload);
    assert!(h.contains("200 OK"));
    let d = parse_json(&b).unwrap();
    assert_eq!(d.get_bool("ok"), Some(true));
    let stats = d.get("stats").expect("stats");
    assert!(
        stats.get_number("added").unwrap_or(0.0) > 0.0,
        "Expected naming diff between preserve and idiomatic: {}",
        b
    );
}

#[test]
fn test_v1_5_3_diff_all_presets_and_strict_safe_codegen() {
    // 1. C++ -> Rust: Strict Safe Off vs On on real example file
    let cpp_code = std::fs::read_to_string("examples/cpp_to_rust/01_basics_and_math.cpp").unwrap();
    let payload_strict = JsonValue::Object(vec![
        ("code".into(), JsonValue::Str(cpp_code)),
        ("from".into(), JsonValue::Str("cpp".into())),
        ("to".into(), JsonValue::Str("rust".into())),
        (
            "config_a".into(),
            JsonValue::Object(vec![
                ("cpp_std".into(), JsonValue::Str("c++20".into())),
                ("naming_style".into(), JsonValue::Str("preserve".into())),
                ("strict_safe".into(), JsonValue::Bool(false)),
            ]),
        ),
        (
            "config_b".into(),
            JsonValue::Object(vec![
                ("cpp_std".into(), JsonValue::Str("c++20".into())),
                ("naming_style".into(), JsonValue::Str("preserve".into())),
                ("strict_safe".into(), JsonValue::Bool(true)),
            ]),
        ),
    ])
    .to_json_string();
    let (h, b) = http_post("/api/diff", &payload_strict);
    assert!(h.contains("200 OK"));
    let d = parse_json(&b).unwrap();
    assert_eq!(d.get_bool("ok"), Some(true));
    assert!(
        d.get("stats").and_then(|s| s.get_number("added")).unwrap_or(0.0) >= 2.0,
        "Expected Strict Safe Off vs On diff on C++ example: {}",
        b
    );
    let strict_rust = d.get_str("right_code").unwrap_or("");
    assert!(strict_rust.contains("#![forbid(unsafe_code)]"));

    // Verify strict-safe generated Rust compiles with rustc
    let tmp_dir = std::env::temp_dir().join("oxidebridge_v153_strict_test");
    let _ = std::fs::create_dir_all(&tmp_dir);
    let rs_path = tmp_dir.join("strict_safe.rs");
    let bin_path = tmp_dir.join("strict_safe_bin");
    std::fs::write(&rs_path, strict_rust).unwrap();
    let rustc_out = std::process::Command::new("rustc")
        .arg(&rs_path)
        .arg("-o")
        .arg(&bin_path)
        .output()
        .expect("run rustc");
    assert!(
        rustc_out.status.success(),
        "Strict-safe Rust failed to compile: {}",
        String::from_utf8_lossy(&rustc_out.stderr)
    );
    let _ = std::fs::remove_dir_all(&tmp_dir);

    // 2. Rust -> C++: C++17 vs C++23 and Naming Preserve vs Idiomatic
    let rs_code = std::fs::read_to_string("examples/rust_to_cpp/01_basics_and_math.rs").unwrap();
    let payload_cppstd = JsonValue::Object(vec![
        ("code".into(), JsonValue::Str(rs_code.clone())),
        ("from".into(), JsonValue::Str("rust".into())),
        ("to".into(), JsonValue::Str("cpp".into())),
        (
            "config_a".into(),
            JsonValue::Object(vec![
                ("cpp_std".into(), JsonValue::Str("c++17".into())),
                ("naming_style".into(), JsonValue::Str("preserve".into())),
                ("strict_safe".into(), JsonValue::Bool(false)),
            ]),
        ),
        (
            "config_b".into(),
            JsonValue::Object(vec![
                ("cpp_std".into(), JsonValue::Str("c++23".into())),
                ("naming_style".into(), JsonValue::Str("idiomatic".into())),
                ("strict_safe".into(), JsonValue::Bool(false)),
            ]),
        ),
    ])
    .to_json_string();
    let (_, b2) = http_post("/api/diff", &payload_cppstd);
    let d2 = parse_json(&b2).unwrap();
    assert!(
        d2.get("stats").and_then(|s| s.get_number("added")).unwrap_or(0.0) >= 5.0,
        "Expected Rust -> C++ diff: {}",
        b2
    );

    // 3. Rust -> C++: C++ Exceptions Off vs On
    let exc_code = std::fs::read_to_string("examples/v1_4_features/03_result_to_cpp_exceptions.rs").unwrap();
    let payload_exc = JsonValue::Object(vec![
        ("code".into(), JsonValue::Str(exc_code)),
        ("from".into(), JsonValue::Str("rust".into())),
        ("to".into(), JsonValue::Str("cpp".into())),
        (
            "config_a".into(),
            JsonValue::Object(vec![
                ("cpp_std".into(), JsonValue::Str("c++20".into())),
                ("naming_style".into(), JsonValue::Str("preserve".into())),
                ("cpp_exceptions".into(), JsonValue::Bool(false)),
            ]),
        ),
        (
            "config_b".into(),
            JsonValue::Object(vec![
                ("cpp_std".into(), JsonValue::Str("c++20".into())),
                ("naming_style".into(), JsonValue::Str("preserve".into())),
                ("cpp_exceptions".into(), JsonValue::Bool(true)),
            ]),
        ),
    ])
    .to_json_string();
    let (_, b3) = http_post("/api/diff", &payload_exc);
    let d3 = parse_json(&b3).unwrap();
    assert!(
        d3.get("stats").and_then(|s| s.get_number("added")).unwrap_or(0.0) >= 5.0,
        "Expected C++ Exceptions diff: {}",
        b3
    );

    // 4. Multi-file C++ -> Rust: Strict Safe Off vs On + Naming
    let mut files_vec = Vec::new();
    for entry in std::fs::read_dir("examples/cpp_multifile_project").unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_file() {
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            let content = std::fs::read_to_string(&path).unwrap();
            files_vec.push(JsonValue::Object(vec![
                ("path".into(), JsonValue::Str(name)),
                ("content".into(), JsonValue::Str(content)),
            ]));
        }
    }
    let files_json = JsonValue::Array(files_vec);
    let payload_multi = JsonValue::Object(vec![
        ("project_name".into(), JsonValue::Str("cpp_multifile_project".into())),
        ("from".into(), JsonValue::Str("cpp".into())),
        ("to".into(), JsonValue::Str("rust".into())),
        ("files".into(), files_json),
        (
            "config_a".into(),
            JsonValue::Object(vec![
                ("cpp_std".into(), JsonValue::Str("c++20".into())),
                ("naming_style".into(), JsonValue::Str("preserve".into())),
                ("strict_safe".into(), JsonValue::Bool(false)),
            ]),
        ),
        (
            "config_b".into(),
            JsonValue::Object(vec![
                ("cpp_std".into(), JsonValue::Str("c++20".into())),
                ("naming_style".into(), JsonValue::Str("idiomatic".into())),
                ("strict_safe".into(), JsonValue::Bool(true)),
            ]),
        ),
    ])
    .to_json_string();
    let (_, b4) = http_post("/api/diff", &payload_multi);
    let d4 = parse_json(&b4).unwrap();
    assert!(
        d4.get("stats").and_then(|s| s.get_number("added")).unwrap_or(0.0) >= 7.0,
        "Expected multi-file Strict Safe + Naming diff: {}",
        b4
    );
}

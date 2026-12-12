use oxide_bridge::diagnostics::Language;
use oxide_bridge::json::{parse_json, JsonValue};
use oxide_bridge::{server, transpile, transpile_cpp_to_rust, transpile_rust_to_cpp, verifier};
use std::fs;
use std::path::Path;

#[test]
fn test_rust_to_cpp_keyword_sanitization() {
    let rs = r#"
        struct Foo { x: i32 }
        impl Foo {
            fn new(x: i32) -> Self { Self { x } }
            fn get(&self) -> i32 { self.x }
        }
        fn main() {
            let f: Foo = Foo::new(42);
            println!("{}", f.get());
        }
    "#;
    let cpp = transpile_rust_to_cpp(rs).expect("transpile failed");
    assert!(cpp.contains("create("));
    assert!(!cpp.contains("Foo::new("));
    let rep = verifier::verify_equivalence(rs, Language::Rust, &cpp, Language::Cpp);
    assert!(rep.success, "{}", rep.error.unwrap_or_default());
}

#[test]
fn test_cpp_to_rust_mutability_inference() {
    let cpp = r#"
        #include <iostream>
        int main() {
            int immutable_v = 10;
            int mutable_v = 20;
            mutable_v += 5;
            std::cout << immutable_v << " " << mutable_v << "\n";
            return 0;
        }
    "#;
    let rs = transpile_cpp_to_rust(cpp).expect("transpile failed");
    assert!(rs.contains("let immutable_v: i32 = 10;"));
    assert!(rs.contains("let mut mutable_v: i32 = 20;"));
    let rep = verifier::verify_equivalence(cpp, Language::Cpp, &rs, Language::Rust);
    assert!(rep.success, "{}", rep.error.unwrap_or_default());
}

#[test]
fn test_all_rust_to_cpp_examples() {
    let dir = Path::new("examples/rust_to_cpp");
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("examples/rust_to_cpp missing")
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 6);

    for path in files {
        let src = fs::read_to_string(&path).unwrap();
        let res = transpile(&src, Language::Rust, Language::Cpp)
            .unwrap_or_else(|e| panic!("Transpile failed for {:?}: {}", path, e));
        let rep = verifier::verify_equivalence(&src, Language::Rust, &res.code, Language::Cpp);
        assert!(
            rep.success,
            "E2E verify failed for {:?}:\n{}",
            path,
            rep.error.unwrap_or_default()
        );
    }
}

#[test]
fn test_all_cpp_to_rust_examples() {
    let dir = Path::new("examples/cpp_to_rust");
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("examples/cpp_to_rust missing")
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "cpp"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 5);

    for path in files {
        let src = fs::read_to_string(&path).unwrap();
        let res = transpile(&src, Language::Cpp, Language::Rust)
            .unwrap_or_else(|e| panic!("Transpile failed for {:?}: {}", path, e));
        let rep = verifier::verify_equivalence(&src, Language::Cpp, &res.code, Language::Rust);
        assert!(
            rep.success,
            "E2E verify failed for {:?}:\n{}",
            path,
            rep.error.unwrap_or_default()
        );
    }
}

#[test]
fn test_json_roundtrip_and_escaping() {
    let original = JsonValue::Object(vec![
        ("msg".into(), JsonValue::Str("Merhaba \"Oxide\"\nYeni\\Satır\tğüşıöç".into())),
        ("ok".into(), JsonValue::Bool(true)),
        ("count".into(), JsonValue::Number(42.0)),
        ("empty".into(), JsonValue::Null),
        (
            "items".into(),
            JsonValue::Array(vec![JsonValue::Number(1.0), JsonValue::Str("a".into())]),
        ),
    ]);
    let serialized = original.to_json_string();
    let parsed = parse_json(&serialized).expect("JSON parse failed");
    assert_eq!(original, parsed);
}

fn split_http_response(raw: &[u8]) -> (String, String) {
    let text = String::from_utf8(raw.to_vec()).expect("UTF-8 HTTP response");
    let (head, body) = text.split_once("\r\n\r\n").expect("HTTP separator");
    (head.to_string(), body.to_string())
}

fn http_post(path: &str, json_body: &str) -> (String, String) {
    let req = format!(
        "POST {} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        path,
        json_body.len(),
        json_body
    );
    let resp = server::handle_request_bytes(req.as_bytes());
    split_http_response(&resp)
}

fn http_get(path: &str) -> (String, String) {
    let req = format!("GET {} HTTP/1.1\r\nHost: localhost\r\n\r\n", path);
    let resp = server::handle_request_bytes(req.as_bytes());
    split_http_response(&resp)
}

#[test]
fn test_ui_http_routes_end_to_end() {
    let (h, b) = http_get("/");
    assert!(h.contains("200 OK"));
    assert!(b.contains("OxideBridge"));

    let (h, b) = http_get("/styles.css");
    assert!(h.contains("200 OK"));
    assert!(b.contains(".app-shell"));

    let (h, b) = http_get("/app.js");
    assert!(h.contains("200 OK"));
    assert!(b.contains("runTranspile"));

    let (h, b) = http_get("/api/health");
    assert!(h.contains("200 OK"));
    let health = parse_json(&b).unwrap();
    assert_eq!(health.get_str("status"), Some("ok"));
    assert_eq!(health.get_str("version"), Some(env!("CARGO_PKG_VERSION")));

    let (h, b) = http_get("/api/examples");
    assert!(h.contains("200 OK"));
    let ex_list = parse_json(&b).unwrap();
    assert_eq!(ex_list.get_bool("ok"), Some(true));

    let (h, _) = http_get("/api/example?path=../Cargo.toml");
    assert!(h.contains("403 Forbidden"));

    let (h, b) = http_get("/api/example?path=examples/rust_to_cpp/01_basics_and_math.rs");
    assert!(h.contains("200 OK"));
    let ex = parse_json(&b).unwrap();
    assert_eq!(ex.get_bool("ok"), Some(true));
    assert_eq!(ex.get_str("from"), Some("rust"));

    let cpp_code = "#include <iostream>\nint main() { std::cout << 7 * 6 << std::endl; return 0; }";
    let payload = JsonValue::Object(vec![
        ("code".into(), JsonValue::Str(cpp_code.into())),
        ("from".into(), JsonValue::Str("cpp".into())),
        ("to".into(), JsonValue::Str("rust".into())),
    ])
    .to_json_string();
    let (h, b) = http_post("/api/transpile", &payload);
    assert!(h.contains("200 OK"));
    let tr = parse_json(&b).unwrap();
    assert_eq!(tr.get_bool("ok"), Some(true));
    assert!(tr.get_str("code").unwrap().contains("println!"));

    let (h, b) = http_post("/api/verify", &payload);
    assert!(h.contains("200 OK"));
    let ver = parse_json(&b).unwrap();
    assert_eq!(ver.get_bool("ok"), Some(true));
    let v_obj = ver.get("verify").unwrap();
    assert_eq!(v_obj.get_bool("success"), Some(true));
    assert_eq!(v_obj.get_str("target_stdout"), Some("42\n"));

    let (h, b) = http_post("/api/dump-ir", &payload);
    assert!(h.contains("200 OK"));
    let ir_res = parse_json(&b).unwrap();
    assert_eq!(ir_res.get_bool("ok"), Some(true));
    assert!(ir_res.get_str("ir").unwrap().contains("fn main"));

    let batch_payload = JsonValue::Object(vec![
        ("input_dir".into(), JsonValue::Str("examples/cpp_to_rust".into())),
        ("output_dir".into(), JsonValue::Str("generated/ui_batch_test".into())),
        ("to".into(), JsonValue::Str("rust".into())),
        ("verify".into(), JsonValue::Bool(false)),
    ])
    .to_json_string();
    let (h, b) = http_post("/api/batch", &batch_payload);
    assert!(h.contains("200 OK"));
    let batch_res = parse_json(&b).unwrap();
    assert_eq!(batch_res.get_bool("ok"), Some(true));
    assert_eq!(batch_res.get("passed"), Some(&JsonValue::Number(5.0)));
    let _ = fs::remove_dir_all("generated/ui_batch_test");
}

#[test]
fn test_all_cpp_stress_tests() {
    let dir = Path::new("examples/cpp_stress_tests");
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("examples/cpp_stress_tests missing")
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "cpp"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 5);

    for path in files {
        let src = fs::read_to_string(&path).unwrap();
        let res = transpile(&src, Language::Cpp, Language::Rust)
            .unwrap_or_else(|e| panic!("Transpile failed for {:?}: {}", path, e));
        let rep = verifier::verify_equivalence(&src, Language::Cpp, &res.code, Language::Rust);
        assert!(
            rep.success,
            "Stress test E2E verify failed for {:?}:\n--- Generated Rust ---\n{}\n--- Error ---\n{}",
            path,
            res.code,
            rep.error.unwrap_or_default()
        );
    }
}

#[test]
fn test_all_cpp_stress_tests_v2() {
    let dir = Path::new("examples/cpp_stress_tests_v2");
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("examples/cpp_stress_tests_v2 missing")
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "cpp"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 5);

    for path in files {
        let src = fs::read_to_string(&path).unwrap();
        let res = transpile(&src, Language::Cpp, Language::Rust)
            .unwrap_or_else(|e| panic!("Transpile failed for {:?}: {}", path, e));
        let rep = verifier::verify_equivalence(&src, Language::Cpp, &res.code, Language::Rust);
        assert!(
            rep.success,
            "Stress v2 E2E verify failed for {:?}:\n--- Generated Rust ---\n{}\n--- Error ---\n{}",
            path,
            res.code,
            rep.error.unwrap_or_default()
        );
    }
}

#[test]
fn test_all_cpp_edge_cases() {
    let dir = Path::new("examples/cpp_edge_cases");
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("examples/cpp_edge_cases missing")
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "cpp"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 5);

    for path in files {
        let src = fs::read_to_string(&path).unwrap();
        let res = transpile(&src, Language::Cpp, Language::Rust)
            .unwrap_or_else(|e| panic!("Transpile failed for {:?}: {}", path, e));
        let rep = verifier::verify_equivalence(&src, Language::Cpp, &res.code, Language::Rust);
        assert!(
            rep.success,
            "Edge case E2E verify failed for {:?}:\n--- Generated Rust ---\n{}\n--- Error ---\n{}",
            path,
            res.code,
            rep.error.unwrap_or_default()
        );
    }
}

#[test]
fn test_all_cpp_stress_tests_v3() {
    let dir = Path::new("examples/cpp_stress_tests_v3");
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("examples/cpp_stress_tests_v3 missing")
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "cpp"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 5);

    for path in files {
        let src = fs::read_to_string(&path).unwrap();
        let res = transpile(&src, Language::Cpp, Language::Rust)
            .unwrap_or_else(|e| panic!("Transpile failed for {:?}: {}", path, e));
        let rep = verifier::verify_equivalence(&src, Language::Cpp, &res.code, Language::Rust);
        assert!(
            rep.success,
            "Stress v3 E2E verify failed for {:?}:\n--- Generated Rust ---\n{}\n--- Error ---\n{}",
            path,
            res.code,
            rep.error.unwrap_or_default()
        );
    }
}

#[test]
fn test_all_cpp_advanced_stdlib() {
    let dir = Path::new("examples/cpp_advanced_stdlib");
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("examples/cpp_advanced_stdlib missing")
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "cpp"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 6);

    for path in files {
        let src = fs::read_to_string(&path).unwrap();
        let res = transpile(&src, Language::Cpp, Language::Rust)
            .unwrap_or_else(|e| panic!("Transpile failed for {:?}: {}", path, e));
        let rep = verifier::verify_equivalence(&src, Language::Cpp, &res.code, Language::Rust);
        assert!(
            rep.success,
            "Advanced stdlib E2E verify failed for {:?}:\n--- Generated Rust ---\n{}\n--- Error ---\n{}",
            path,
            res.code,
            rep.error.unwrap_or_default()
        );
    }
}

#[test]
fn test_cpp_multifile_project_e2e() {
    let dir = Path::new("examples/cpp_multifile_project");
    let mut cpp_files = Vec::new();
    for entry in fs::read_dir(dir).expect("examples/cpp_multifile_project missing") {
        let p = entry.unwrap().path();
        if p.is_file() {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            let content = fs::read_to_string(&p).unwrap();
            cpp_files.push(oxide_bridge::project::ProjectFile {
                path: name,
                content,
            });
        }
    }
    assert_eq!(cpp_files.len(), 6);

    let res = oxide_bridge::project::transpile_cpp_project("cpp_multifile_project", &cpp_files)
        .expect("Multi-file project transpile failed");

    let guards: Vec<&str> = res
        .analysis
        .header_guards
        .iter()
        .map(|(_, g)| g.as_str())
        .collect();
    assert!(guards.contains(&"COMMON_H"));
    assert!(guards.contains(&"ENTITY_H"));
    assert!(guards.contains(&"SCENE_H"));
    assert!(res.analysis.forward_decls.iter().any(|d| d == "Entity"));
    assert!(res.analysis.forward_decls.iter().any(|d| d == "Scene"));
    assert!(
        !res.analysis.circular_deps.is_empty(),
        "Expected circular dependency detection between entity.h and scene.h"
    );

    let find_out = |p: &str| {
        res.files
            .iter()
            .find(|f| f.path == p)
            .unwrap_or_else(|| panic!("Missing generated file {}", p))
            .content
            .as_str()
    };

    let _cargo = find_out("Cargo.toml");
    let main_rs = find_out("src/main.rs");
    let common_rs = find_out("src/common.rs");
    let entity_rs = find_out("src/entity.rs");
    let scene_rs = find_out("src/scene.rs");

    assert!(common_rs.contains("pub static g_total_ticks"));
    assert!(common_rs.contains("pub static g_bonus"));
    assert!(common_rs.contains("pub fn clamp_score"));
    assert!(common_rs.contains("pub fn scale_points"));

    for (name, code) in [
        ("src/entity.rs", entity_rs),
        ("src/scene.rs", scene_rs),
        ("src/main.rs", main_rs),
    ] {
        assert!(
            code.contains("fn internal_calc"),
            "{} should contain private fn internal_calc",
            name
        );
        assert!(
            !code.contains("pub fn internal_calc"),
            "{} must NOT expose static internal_calc as pub",
            name
        );
    }

    let rep = oxide_bridge::verifier::verify_cpp_project_equivalence(&cpp_files, &res.files);
    assert!(
        rep.success,
        "Multi-file E2E verify failed:\n--- Error ---\n{}",
        rep.error.unwrap_or_default()
    );
    assert_eq!(rep.target_stdout, "frame=3 ticks=4 total=316 local=103\n");
}

#[test]
fn test_multifile_http_api_and_zip() {
    let (h, b) = http_get("/api/project-examples");
    assert!(h.contains("200 OK"));
    let list = parse_json(&b).unwrap();
    assert_eq!(list.get_bool("ok"), Some(true));

    let (h, b) = http_get("/api/project-example?path=examples/cpp_multifile_project");
    assert!(h.contains("200 OK"));
    let ex = parse_json(&b).unwrap();
    assert_eq!(ex.get_bool("ok"), Some(true));
    let files_arr = ex.get_array("files").unwrap();
    assert_eq!(files_arr.len(), 6);

    let proj_payload = JsonValue::Object(vec![
        ("project_name".into(), JsonValue::Str("demo_proj".into())),
        ("files".into(), JsonValue::Array(files_arr.to_vec())),
    ])
    .to_json_string();

    let (h, b) = http_post("/api/transpile-project", &proj_payload);
    assert!(h.contains("200 OK"));
    let tr = parse_json(&b).unwrap();
    assert_eq!(tr.get_bool("ok"), Some(true));
    let out_files = tr.get_array("files").unwrap();
    assert!(out_files.len() >= 5);

    let (h, b) = http_post("/api/verify-project", &proj_payload);
    assert!(h.contains("200 OK"));
    let ver = parse_json(&b).unwrap();
    assert_eq!(ver.get_bool("ok"), Some(true));
    let v_obj = ver.get("verify").unwrap();
    assert_eq!(v_obj.get_bool("success"), Some(true));
    assert_eq!(
        v_obj.get_str("target_stdout"),
        Some("frame=3 ticks=4 total=316 local=103\n")
    );

    // Binary ZIP export
    let zip_payload = JsonValue::Object(vec![
        ("project_name".into(), JsonValue::Str("demo_proj".into())),
        ("files".into(), JsonValue::Array(out_files.to_vec())),
    ])
    .to_json_string();
    let req = format!(
        "POST /api/export-zip HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        zip_payload.len(),
        zip_payload
    );
    let raw_zip_resp = oxide_bridge::server::handle_request_bytes(req.as_bytes());
    let hdr_end = raw_zip_resp
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap()
        + 4;
    let hdr_str = String::from_utf8_lossy(&raw_zip_resp[..hdr_end]);
    assert!(hdr_str.contains("200 OK"));
    assert!(hdr_str.contains("application/zip"));
    let zip_bytes = &raw_zip_resp[hdr_end..];
    assert!(zip_bytes.starts_with(b"PK\x03\x04"));

    // Base64 ZIP export (for native macOS app)
    let zip_b64_payload = JsonValue::Object(vec![
        ("project_name".into(), JsonValue::Str("demo_proj".into())),
        ("files".into(), JsonValue::Array(out_files.to_vec())),
        ("base64".into(), JsonValue::Bool(true)),
    ])
    .to_json_string();
    let (h, b) = http_post("/api/export-zip", &zip_b64_payload);
    assert!(h.contains("200 OK"));
    let b64_res = parse_json(&b).unwrap();
    assert_eq!(b64_res.get_bool("ok"), Some(true));
    assert!(b64_res.get_str("base64").unwrap().starts_with("UEsDB"));
}

#[test]
fn test_cpp_multifile_mini_engine_e2e() {
    let dir = Path::new("examples/cpp_multifile_mini_engine");
    let mut cpp_files = Vec::new();
    for entry in fs::read_dir(dir).expect("examples/cpp_multifile_mini_engine missing") {
        let p = entry.unwrap().path();
        if p.is_file() {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            let content = fs::read_to_string(&p).unwrap();
            cpp_files.push(oxide_bridge::project::ProjectFile {
                path: name,
                content,
            });
        }
    }
    assert_eq!(cpp_files.len(), 6);

    let res = oxide_bridge::project::transpile_cpp_project("mini_engine", &cpp_files)
        .expect("mini_engine transpile failed");
    let rep = oxide_bridge::verifier::verify_cpp_project_equivalence(&cpp_files, &res.files);
    assert!(
        rep.success,
        "mini_engine E2E verify failed:\n--- Error ---\n{}",
        rep.error.unwrap_or_default()
    );
}

#[test]
fn test_cpp_multifile_subdirs_pragma_enum_static_defaults() {
    use oxide_bridge::project::{transpile_cpp_project, ProjectFile};
    let cpp_files = vec![
        ProjectFile {
            path: "include/config.hpp".into(),
            content: r#"#pragma once
constexpr int BASE_WEIGHT = 3;
using Score = int;
enum class Role { Scout, Guard };
extern int g_global_bonus;
inline int apply_bonus(int x) { return x + g_global_bonus; }
"#
            .into(),
        },
        ProjectFile {
            path: "include/worker.hpp".into(),
            content: r#"#pragma once
#include "config.hpp"
class Worker {
public:
    static int created_count;
    int id;
    Role role;
    Score score;
    Worker(int id, Role role, Score score = 10);
    int step(int delta = 5);
    int report() const;
};
"#
            .into(),
        },
        ProjectFile {
            path: "src/worker.cpp".into(),
            content: r#"#include "../include/worker.hpp"
int g_global_bonus = 7;
int Worker::created_count = 0;

static int local_scale(int x) { return x * BASE_WEIGHT; }

Worker::Worker(int id, Role role, Score score) : id(id), role(role), score(score) {
    created_count++;
}

int Worker::step(int delta) {
    score = apply_bonus(score + local_scale(delta));
    return score;
}

int Worker::report() const {
    return score + (role == Role::Guard ? 100 : 0);
}
"#
            .into(),
        },
        ProjectFile {
            path: "src/main.cpp".into(),
            content: r#"#include <iostream>
#include "../include/worker.hpp"

static int local_scale(int x) { return x + 1; }

int main() {
    Worker w1(1, Role::Scout);
    Worker w2(2, Role::Guard, 20);
    w1.step();
    w2.step(2);
    std::cout << "count=" << Worker::created_count
              << " w1=" << w1.report()
              << " w2=" << w2.report()
              << " loc=" << local_scale(9) << "\n";
    return 0;
}
"#
            .into(),
        },
    ];
    let res = transpile_cpp_project("subdir_proj", &cpp_files)
        .expect("subdir_proj transpile failed");
    let rep = oxide_bridge::verifier::verify_cpp_project_equivalence(&cpp_files, &res.files);
    assert!(
        rep.success,
        "subdir_proj E2E verify failed:\n--- Error ---\n{}",
        rep.error.unwrap_or_default()
    );
}

#[test]
fn test_cpp_multifile_cross_module_polymorphism() {
    use oxide_bridge::project::{transpile_cpp_project, ProjectFile};
    let cpp_files = vec![
        ProjectFile {
            path: "shape.h".into(),
            content: r#"#ifndef SHAPE_H
#define SHAPE_H
struct Shape {
    int id;
    Shape(int id) : id(id) {}
    virtual int area() const { return 0; }
    virtual ~Shape() = default;
};
#endif
"#
            .into(),
        },
        ProjectFile {
            path: "circle.h".into(),
            content: r#"#ifndef CIRCLE_H
#define CIRCLE_H
#include "shape.h"
struct Circle : public Shape {
    int r;
    Circle(int id, int r);
    int area() const override;
};
#endif
"#
            .into(),
        },
        ProjectFile {
            path: "circle.cpp".into(),
            content: r#"#include "circle.h"
Circle::Circle(int id, int r) : Shape(id), r(r) {}
int Circle::area() const { return 3 * r * r; }
"#
            .into(),
        },
        ProjectFile {
            path: "rect.h".into(),
            content: r#"#ifndef RECT_H
#define RECT_H
#include "shape.h"
struct Rect : public Shape {
    int w;
    int h;
    Rect(int id, int w, int h);
    int area() const override;
};
#endif
"#
            .into(),
        },
        ProjectFile {
            path: "rect.cpp".into(),
            content: r#"#include "rect.h"
Rect::Rect(int id, int w, int h) : Shape(id), w(w), h(h) {}
int Rect::area() const { return w * h; }
"#
            .into(),
        },
        ProjectFile {
            path: "main.cpp".into(),
            content: r#"#include <iostream>
#include "circle.h"
#include "rect.h"

int measure(const Shape* s) { return s->area(); }

int main() {
    Circle c(1, 4);
    Rect r(2, 5, 6);
    std::cout << "c=" << measure(&c) << " r=" << measure(&r) << "\n";
    return 0;
}
"#
            .into(),
        },
    ];
    let res = transpile_cpp_project("poly_proj", &cpp_files)
        .expect("poly_proj transpile failed");
    let rep = oxide_bridge::verifier::verify_cpp_project_equivalence(&cpp_files, &res.files);
    assert!(
        rep.success,
        "poly_proj E2E verify failed:\n--- Error ---\n{}",
        rep.error.unwrap_or_default()
    );
}

#[test]
fn test_cpp_multifile_split_class_templates_namespaces() {
    use oxide_bridge::project::{transpile_cpp_project, ProjectFile};
    let cpp_files = vec![
        ProjectFile {
            path: "math_ops.hpp".into(),
            content: r#"#pragma once
namespace Math {
    template <typename T>
    T clamp_v(T v, T lo, T hi) {
        if (v < lo) return lo;
        if (v > hi) return hi;
        return v;
    }
}
"#
            .into(),
        },
        ProjectFile {
            path: "acc.h".into(),
            content: r#"#ifndef ACC_H
#define ACC_H
struct Accumulator {
    int value;
    Accumulator(int v);
    void add_part1(int x);
    void add_part2(int x);
};
#endif
"#
            .into(),
        },
        ProjectFile {
            path: "acc_part1.cpp".into(),
            content: r#"#include "acc.h"
#include "math_ops.hpp"
static int s_factor = 2;
static int helper(int x) { return x * s_factor; }

Accumulator::Accumulator(int v) : value(v) {}
void Accumulator::add_part1(int x) {
    value += Math::clamp_v(helper(x), 0, 50);
}
"#
            .into(),
        },
        ProjectFile {
            path: "acc_part2.cpp".into(),
            content: r#"#include "acc.h"
static int s_factor = 10;
static int helper(int x) { return x + s_factor; }

void Accumulator::add_part2(int x) {
    value += helper(x);
}
"#
            .into(),
        },
        ProjectFile {
            path: "main.cpp".into(),
            content: r#"#include <iostream>
#include "acc.h"
int main() {
    Accumulator a(5);
    a.add_part1(12);
    a.add_part2(3);
    std::cout << "acc=" << a.value << "\n";
    return 0;
}
"#
            .into(),
        },
    ];
    let res = transpile_cpp_project("split_proj", &cpp_files)
        .expect("split_proj transpile failed");
    let rep = oxide_bridge::verifier::verify_cpp_project_equivalence(&cpp_files, &res.files);
    assert!(
        rep.success,
        "split_proj E2E verify failed:\n--- Error ---\n{}",
        rep.error.unwrap_or_default()
    );
}

#[test]
fn test_cpp_multifile_3way_cycle_and_nonprim_globals() {
    use oxide_bridge::project::{transpile_cpp_project, ProjectFile};
    let cpp_files = vec![
        ProjectFile {
            path: "a.h".into(),
            content: r#"#ifndef A_H
#define A_H
#include <string>
#include <vector>
extern std::string g_prefix;
extern std::vector<int> g_log;
class NodeB;
struct NodeA {
    int val;
    NodeA(int v) : val(v) {}
    int ping(const NodeB* b) const;
};
#include "b.h"
#endif
"#
            .into(),
        },
        ProjectFile {
            path: "b.h".into(),
            content: r#"#ifndef B_H
#define B_H
#include "c.h"
struct NodeB {
    int val;
    NodeB(int v) : val(v) {}
};
#endif
"#
            .into(),
        },
        ProjectFile {
            path: "c.h".into(),
            content: r#"#ifndef C_H
#define C_H
#include "a.h"
inline int next_seq() {
    static int counter = 0;
    counter++;
    return counter;
}
#endif
"#
            .into(),
        },
        ProjectFile {
            path: "a.cpp".into(),
            content: r#"#include "a.h"
std::string g_prefix = "LOG";
std::vector<int> g_log;
int NodeA::ping(const NodeB* b) const {
    int seq = next_seq();
    g_log.push_back(val + b->val + seq);
    return g_log.back();
}
"#
            .into(),
        },
        ProjectFile {
            path: "main.cpp".into(),
            content: r#"#include <iostream>
#include "a.h"
int main() {
    NodeA a(10);
    NodeB b(20);
    int r1 = a.ping(&b);
    int r2 = a.ping(&b);
    std::cout << g_prefix << ":" << r1 << "," << r2 << ",len=" << g_log.size() << "\n";
    return 0;
}
"#
            .into(),
        },
    ];
    let res = transpile_cpp_project("cycle3_proj", &cpp_files)
        .expect("cycle3_proj transpile failed");
    assert!(!res.analysis.circular_deps.is_empty());
    let rep = oxide_bridge::verifier::verify_cpp_project_equivalence(&cpp_files, &res.files);
    assert!(
        rep.success,
        "cycle3_proj E2E verify failed:\n--- Error ---\n{}",
        rep.error.unwrap_or_default()
    );
}

fn verify_rust_suite(dir_path: &str, expected_count: usize, label: &str) {
    let dir = Path::new(dir_path);
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|_| panic!("{} missing", dir_path))
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect();
    files.sort();
    assert_eq!(files.len(), expected_count);

    for path in files {
        let src = fs::read_to_string(&path).unwrap();
        let res = transpile(&src, Language::Rust, Language::Cpp)
            .unwrap_or_else(|e| panic!("{} transpile failed for {:?}: {}", label, path, e));
        let rep = verifier::verify_equivalence(&src, Language::Rust, &res.code, Language::Cpp);
        assert!(
            rep.success,
            "{} E2E verify failed for {:?}:\n--- Generated C++20 ---\n{}\n--- Error ---\n{}",
            label,
            path,
            res.code,
            rep.error.unwrap_or_default()
        );
    }
}

#[test]
fn test_all_rust_edge_cases() {
    verify_rust_suite("examples/rust_edge_cases", 5, "Rust edge cases");
}

#[test]
fn test_all_rust_advanced_stdlib() {
    verify_rust_suite("examples/rust_advanced_stdlib", 5, "Rust advanced stdlib");
}

#[test]
fn test_all_rust_stress_tests() {
    verify_rust_suite("examples/rust_stress_tests", 5, "Rust stress tests");
}

#[test]
fn test_batch_absolute_paths_and_traversal_guard() {
    let base = std::env::temp_dir().join(format!("oxidebridge_abs_batch_{}", std::process::id()));
    let in_dir = base.join("in");
    let out_dir = base.join("out");
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&in_dir).unwrap();
    fs::write(
        in_dir.join("sample.rs"),
        "fn add(a: i32, b: i32) -> i32 { a + b }\nfn main() { println!(\"{}\", add(2, 3)); }\n",
    )
    .unwrap();

    let payload = JsonValue::Object(vec![
        (
            "input_dir".into(),
            JsonValue::Str(in_dir.to_string_lossy().into_owned()),
        ),
        (
            "output_dir".into(),
            JsonValue::Str(out_dir.to_string_lossy().into_owned()),
        ),
        ("to".into(), JsonValue::Str("cpp".into())),
        ("verify".into(), JsonValue::Bool(false)),
    ])
    .to_json_string();

    let (headers, body) = http_post("/api/batch", &payload);
    assert!(headers.contains("200 OK"), "headers: {}", headers);
    let res = parse_json(&body).unwrap();
    assert_eq!(res.get_bool("ok"), Some(true));
    assert_eq!(res.get("total"), Some(&JsonValue::Number(1.0)));
    assert_eq!(res.get("passed"), Some(&JsonValue::Number(1.0)));
    assert!(out_dir.join("sample.cpp").is_file());

    let bad_payload = JsonValue::Object(vec![
        ("input_dir".into(), JsonValue::Str("../outside".into())),
        (
            "output_dir".into(),
            JsonValue::Str(out_dir.to_string_lossy().into_owned()),
        ),
    ])
    .to_json_string();
    let (bad_headers, _) = http_post("/api/batch", &bad_payload);
    assert!(bad_headers.contains("403"), "expected 403, got {}", bad_headers);

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn test_batch_multifile_cpp_projects_auto_detected() {
    for proj in ["cpp_multifile_project", "cpp_multifile_mini_engine"] {
        let out_dir = std::env::temp_dir().join(format!(
            "oxidebridge_batch_proj_{}_{}",
            proj,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&out_dir);

        let payload = JsonValue::Object(vec![
            ("input_dir".into(), JsonValue::Str(format!("examples/{}", proj))),
            (
                "output_dir".into(),
                JsonValue::Str(out_dir.to_string_lossy().into_owned()),
            ),
            ("to".into(), JsonValue::Str("auto".into())),
            ("verify".into(), JsonValue::Bool(true)),
        ])
        .to_json_string();

        let (headers, body) = http_post("/api/batch", &payload);
        assert!(headers.contains("200 OK"), "headers: {}", headers);
        let res = parse_json(&body).unwrap();
        assert_eq!(res.get_bool("ok"), Some(true));
        assert_eq!(res.get_bool("project_mode"), Some(true));
        let total = res.get("total").and_then(|v| match v {
            JsonValue::Number(n) => Some(*n),
            _ => None,
        });
        let passed = res.get("passed").and_then(|v| match v {
            JsonValue::Number(n) => Some(*n),
            _ => None,
        });
        assert!(total.is_some() && total == passed && total.unwrap() >= 4.0, "res={}", body);
        assert!(out_dir.join("Cargo.toml").is_file());
        assert!(out_dir.join("src").join("main.rs").is_file());

        let _ = fs::remove_dir_all(&out_dir);
    }
}

#[test]
fn test_project_dump_ir_and_load_project_dir() {
    let bad_payload = JsonValue::Object(vec![
        ("path".into(), JsonValue::Str("../outside".into())),
    ])
    .to_json_string();
    let (bad_h, _) = http_post("/api/load-project-dir", &bad_payload);
    assert!(bad_h.contains("403"), "expected 403, got {}", bad_h);

    let load_payload = JsonValue::Object(vec![
        ("path".into(), JsonValue::Str("examples/cpp_multifile_mini_engine".into())),
    ])
    .to_json_string();
    let (load_h, load_b) = http_post("/api/load-project-dir", &load_payload);
    assert!(load_h.contains("200 OK"));
    let loaded = parse_json(&load_b).unwrap();
    assert_eq!(loaded.get_bool("ok"), Some(true));
    let files_val = loaded.get("files").cloned().unwrap();

    let ir_payload = JsonValue::Object(vec![
        ("files".into(), files_val),
        ("active_path".into(), JsonValue::Str("main.cpp".into())),
        ("from".into(), JsonValue::Str("cpp".into())),
    ])
    .to_json_string();
    let (ir_h, ir_b) = http_post("/api/dump-ir", &ir_payload);
    assert!(ir_h.contains("200 OK"));
    let ir_res = parse_json(&ir_b).unwrap();
    assert_eq!(ir_res.get_bool("ok"), Some(true), "ir_b={}", ir_b);
    assert!(!ir_res.get_str("ir").unwrap_or("").trim().is_empty());
}

#[test]
fn test_verify_prefixed_nested_cpp_project() {
    let cpp_files = vec![
        oxide_bridge::project::ProjectFile {
            path: "myproj/include/math_util.h".into(),
            content: "#pragma once\nint add_one(int x);\n".into(),
        },
        oxide_bridge::project::ProjectFile {
            path: "myproj/src/math_util.cpp".into(),
            content: "#include \"include/math_util.h\"\nint add_one(int x) { return x + 1; }\n".into(),
        },
        oxide_bridge::project::ProjectFile {
            path: "myproj/src/main.cpp".into(),
            content: "#include <iostream>\n#include \"include/math_util.h\"\nint main() { std::cout << add_one(41) << \"\\n\"; return 0; }\n".into(),
        },
    ];
    let res = oxide_bridge::project::transpile_cpp_project("myproj", &cpp_files).unwrap();
    let rep = verifier::verify_cpp_project_equivalence(&cpp_files, &res.files);
    assert!(
        rep.success,
        "Prefixed nested C++ project verify failed:\n{}",
        rep.error.unwrap_or_default()
    );
}

#[test]
fn test_rust_multifile_project_e2e_all_cpp_stds() {
    let dir = Path::new("examples/rust_multifile_project");
    let mut files = Vec::new();
    oxide_bridge::project::collect_rust_project_dir_files(dir, dir, &mut files);
    assert!(files.len() >= 4);

    for std_ver in ["c++17", "c++20", "c++23"] {
        let res = oxide_bridge::project::transpile_rust_project(
            "rust_multifile_project",
            &files,
            std_ver,
            true,
        )
        .unwrap_or_else(|e| panic!("transpile failed for {}: {}", std_ver, e));
        let rep = verifier::verify_rust_project_equivalence(&files, &res.files, Some(std_ver));
        assert!(
            rep.success,
            "rust_multifile_project failed under {}:\n{}",
            std_ver,
            rep.error.unwrap_or_default()
        );
        assert!(rep.orig_bin_bytes > 0 && rep.target_bin_bytes > 0);
    }
}

#[test]
fn test_rust_multifile_vm_e2e_all_cpp_stds() {
    let dir = Path::new("examples/rust_multifile_vm");
    let mut files = Vec::new();
    oxide_bridge::project::collect_rust_project_dir_files(dir, dir, &mut files);
    assert!(files.len() >= 4);

    for std_ver in ["c++17", "c++20", "c++23"] {
        let res = oxide_bridge::project::transpile_rust_project(
            "rust_multifile_vm",
            &files,
            std_ver,
            true,
        )
        .unwrap_or_else(|e| panic!("transpile failed for {}: {}", std_ver, e));
        let rep = verifier::verify_rust_project_equivalence(&files, &res.files, Some(std_ver));
        assert!(
            rep.success,
            "rust_multifile_vm failed under {}:\n{}",
            std_ver,
            rep.error.unwrap_or_default()
        );
    }
}

#[test]
fn test_rust_multifile_adversarial_opposite_patterns() {
    // Contrasting adversarial crate:
    // - colliding private `helper()` in two modules
    // - colliding `pub fn eval()` in two modules (called via `mod_a::eval` vs `mod_b::eval`)
    // - generic `Ring<T>`, recursive `Box<Node>`, BTreeMap + HashSet
    // - C++ keyword names (`class`, `template`, `operator`)
    // - `pub(crate)` visibility + inline `mod inner { ... }`
    let files = vec![
        oxide_bridge::project::ProjectFile {
            path: "src/mod_a.rs".into(),
            content: r#"
use std::collections::BTreeMap;

fn helper(x: i32) -> i32 { x + 10 }

pub fn eval(x: i32) -> i32 { helper(x) }

pub struct Ring<T> {
    pub items: Vec<T>,
}

impl<T> Ring<T> {
    pub fn new() -> Self {
        Ring { items: Vec::new() }
    }
    pub fn push_val(&mut self, v: T) {
        self.items.push(v);
    }
    pub fn count(&self) -> usize {
        self.items.len()
    }
}

pub fn count_freqs(nums: Vec<i32>) -> BTreeMap<i32, i32> {
    let mut m: BTreeMap<i32, i32> = BTreeMap::new();
    for n in nums {
        let cur = *m.get(&n).unwrap_or(&0);
        m.insert(n, cur + 1);
    }
    m
}
"#.into(),
        },
        oxide_bridge::project::ProjectFile {
            path: "src/mod_b.rs".into(),
            content: r#"
use std::collections::HashSet;

fn helper(x: i32) -> i32 { x * 3 }

pub(crate) fn eval(x: i32) -> i32 { helper(x) + 1 }

pub enum Node {
    Leaf(i32),
    Pair(Box<Node>, Box<Node>),
}

impl Node {
    pub fn sum(&self) -> i32 {
        match self {
            Node::Leaf(v) => *v,
            Node::Pair(l, r) => l.sum() + r.sum(),
        }
    }
}

pub mod inner {
    use std::collections::HashSet;
    pub fn unique_count(vals: Vec<i32>) -> usize {
        let mut s: HashSet<i32> = HashSet::new();
        for v in vals {
            s.insert(v);
        }
        s.len()
    }
}
"#.into(),
        },
        oxide_bridge::project::ProjectFile {
            path: "src/main.rs".into(),
            content: r#"
mod mod_a;
mod mod_b;

use mod_a::{Ring, count_freqs};
use mod_b::Node;
use mod_b::inner::unique_count;

fn main() {
    let mut ring: Ring<i32> = Ring::<i32>::new();
    let class = mod_a::eval(5);
    let template = mod_b::eval(5);
    ring.push_val(class);
    ring.push_val(template);

    let tree = Node::Pair(
        Box::new(Node::Leaf(class)),
        Box::new(Node::Leaf(template)),
    );
    let freqs = count_freqs(vec![1, 2, 1, 3, 2, 1]);
    let uniq = unique_count(vec![10, 20, 10, 30]);
    println!(
        "class={} template={} ring={} tree={} f1={} uniq={}",
        class,
        template,
        ring.count(),
        tree.sum(),
        *freqs.get(&1).unwrap_or(&0),
        uniq
    );
}
"#.into(),
        },
    ];

    let res = oxide_bridge::project::transpile_rust_project("adversarial_rs", &files, "c++20", true)
        .expect("adversarial transpile failed");
    let rep = verifier::verify_rust_project_equivalence(&files, &res.files, Some("c++20"));
    assert!(
        rep.success,
        "Adversarial Rust multifile verify failed:\n{}",
        rep.error.unwrap_or_default()
    );

    // Also verify IR dump works on every file
    for f in &files {
        let ir = oxide_bridge::project::dump_rust_project_file_ir(&files, Some(&f.path))
            .unwrap_or_else(|e| panic!("IR dump failed for {}: {}", f.path, e));
        assert!(!ir.trim().is_empty());
    }
}

#[test]
fn test_batch_multifile_rust_and_cpp_projects() {
    for (proj, expect_file) in [
        ("cpp_multifile_project", "Cargo.toml"),
        ("rust_multifile_project", "CMakeLists.txt"),
    ] {
        let out_dir = std::env::temp_dir().join(format!(
            "oxidebridge_batch_bi_{}_{}",
            proj,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&out_dir);
        let payload = JsonValue::Object(vec![
            ("input_dir".into(), JsonValue::Str(format!("examples/{}", proj))),
            ("output_dir".into(), JsonValue::Str(out_dir.to_string_lossy().into_owned())),
            ("to".into(), JsonValue::Str("auto".into())),
            ("verify".into(), JsonValue::Bool(true)),
        ])
        .to_json_string();
        let (h, b) = http_post("/api/batch", &payload);
        assert!(h.contains("200 OK"));
        let res = parse_json(&b).unwrap();
        assert_eq!(res.get_bool("ok"), Some(true));
        assert_eq!(res.get_bool("project_mode"), Some(true));
        assert_eq!(res.get("total"), res.get("passed"), "res={}", b);
        assert!(out_dir.join(expect_file).is_file());
        let _ = fs::remove_dir_all(&out_dir);
    }
}

#[test]
fn test_formatter_and_quality_analyzer() {
    let messy_rust = "fn main(){let x=1;println!(\"{}\",x);}";
    let fmt = oxide_bridge::formatter::format_code(messy_rust, Language::Rust);
    assert!(fmt.formatted, "rustfmt should format messy rust: {:?}", fmt.message);
    assert!(fmt.code.contains("fn main() {\n"));

    let safe_q = oxide_bridge::analyzer::analyze_code("fn f() -> i32 { 42 }\n", Language::Rust, true);
    assert_eq!(safe_q.score, 100);
    assert_eq!(safe_q.grade, "A+");

    let unsafe_rs = "fn f() { unsafe { let p: *mut i32 = std::ptr::null_mut(); } }\n";
    let strict_q = oxide_bridge::analyzer::analyze_code(unsafe_rs, Language::Rust, true);
    assert!(strict_q.score < 85 && strict_q.unsafe_blocks >= 1 && !strict_q.warnings.is_empty());

    let modern_cpp = "#include <vector>\nstd::vector<int> v;\n";
    let legacy_cpp = "int* p = new int(5); free(p);\n";
    let mq = oxide_bridge::analyzer::analyze_code(modern_cpp, Language::Cpp, false);
    let lq = oxide_bridge::analyzer::analyze_code(legacy_cpp, Language::Cpp, false);
    assert!(mq.score > lq.score);
}

#[test]
fn test_benchmark_metrics_and_semver_checker() {
    let rs = "fn main() {\n    let mut s = 0;\n    for i in 0..100 { s += i; }\n    println!(\"{}\", s);\n}\n";
    let cpp = transpile(rs, Language::Rust, Language::Cpp).unwrap().code;
    let rep = verifier::verify_equivalence(rs, Language::Rust, &cpp, Language::Cpp);
    assert!(rep.success);
    assert!(rep.orig_bin_bytes > 0 && rep.target_bin_bytes > 0);
    assert!(rep.orig_run_us > 0 && rep.target_run_us > 0);

    assert!(oxide_bridge::server::is_newer_semver("1.1.0", "v1.1.1"));
    assert!(oxide_bridge::server::is_newer_semver("1.1.0", "1.2.0"));
    assert!(oxide_bridge::server::is_newer_semver("1.2.0", "v1.3.0"));
    assert!(oxide_bridge::server::is_newer_semver("1.1.0", "2.0.0"));
    assert!(!oxide_bridge::server::is_newer_semver("1.2.0", "v1.2.0"));
    assert!(!oxide_bridge::server::is_newer_semver("1.2.0", "v1.1.1"));
}

#[test]
fn test_updater_release_parsing_and_security() {
    use oxide_bridge::updater;

    let sample_json = r###"{
        "tag_name": "v1.3.0",
        "name": "OxideBridge v1.3.0",
        "published_at": "2026-12-01T10:00:00Z",
        "html_url": "https://github.com/DttHiper/OxideBridge/releases/tag/v1.3.0",
        "body": "## Yenilikler\n- Otomatik güncelleme desteği 🚀\n- Türkçe karakter testi: **ğüşıöç**\n- `oxide-bridge` performans artışı",
        "assets": [
            {
                "name": "OxideBridge.dmg",
                "size": 1852270,
                "browser_download_url": "https://github.com/DttHiper/OxideBridge/releases/download/v1.3.0/OxideBridge.dmg"
            },
            {
                "name": "OxideBridge-Windows-x64.zip",
                "size": 2015366,
                "browser_download_url": "https://github.com/DttHiper/OxideBridge/releases/download/v1.3.0/OxideBridge-Windows-x64.zip"
            }
        ]
    }"###;

    let mac_bundle = updater::parse_release_info(sample_json, "1.2.0", "macos", true).unwrap();
    assert!(mac_bundle.update_available);
    assert_eq!(mac_bundle.latest, "v1.3.0");
    assert_eq!(mac_bundle.asset_name.as_deref(), Some("OxideBridge.dmg"));
    assert_eq!(mac_bundle.asset_size, 1852270);
    assert!(mac_bundle.can_direct_install);
    assert_eq!(mac_bundle.install_mode, "replace_app");
    assert!(mac_bundle.notes.contains("ğüşıöç"));

    let mac_cli = updater::parse_release_info(sample_json, "1.2.0", "macos", false).unwrap();
    assert_eq!(mac_cli.asset_name.as_deref(), Some("OxideBridge.dmg"));
    assert!(mac_cli.can_direct_install);
    assert_eq!(mac_cli.install_mode, "open_installer");

    let win = updater::parse_release_info(sample_json, "1.2.0", "windows", false).unwrap();
    assert_eq!(win.asset_name.as_deref(), Some("OxideBridge-Windows-x64.zip"));
    assert_eq!(win.asset_size, 2015366);
    assert!(win.can_direct_install);
    assert_eq!(win.install_mode, "replace_app");

    let linux = updater::parse_release_info(sample_json, "1.2.0", "linux", false).unwrap();
    assert_eq!(linux.asset_name, None);
    assert!(!linux.can_direct_install);
    assert_eq!(linux.install_mode, "open_release_page");

    let same_ver = updater::parse_release_info(sample_json, "1.3.0", "macos", true).unwrap();
    assert!(!same_ver.update_available);

    // URL & asset validation
    assert!(updater::validate_download_url(
        "https://github.com/DttHiper/OxideBridge/releases/download/v1.3.0/OxideBridge.dmg"
    ));
    assert!(!updater::validate_download_url("http://github.com/DttHiper/OxideBridge/releases/download/v1.3.0/OxideBridge.dmg"));
    assert!(!updater::validate_download_url("https://evil.example.com/OxideBridge.dmg"));
    assert!(!updater::validate_download_url(
        "https://github.com/DttHiper/OxideBridge/releases/download/v1.3.0/OxideBridge.dmg;rm -rf /"
    ));

    assert!(updater::validate_asset_name("OxideBridge-Windows-x64.zip"));
    assert!(!updater::validate_asset_name("../OxideBridge.dmg"));
    assert!(!updater::validate_asset_name(".hidden.dmg"));
    assert!(!updater::validate_asset_name("bad name.dmg"));

    // Quoting helpers
    assert_eq!(
        updater::shell_single_quote("/Applications/My 'App'/OxideBridge.app"),
        "'/Applications/My '\\''App'\\''/OxideBridge.app'"
    );
    assert_eq!(
        updater::ps_single_quote(r"C:\Program Files\My 'App'\OxideBridge.exe"),
        r"'C:\Program Files\My ''App''\OxideBridge.exe'"
    );
}

#[test]
fn test_updater_http_endpoints_and_ui_modal_markup() {
    let (h, b) = http_get("/api/update-status");
    assert!(h.contains("200 OK"));
    let st = parse_json(&b).unwrap();
    assert_eq!(st.get_bool("ok"), Some(true));
    assert_eq!(st.get_str("state"), Some("idle"));

    let bad_install = JsonValue::Object(vec![
        ("download_url".into(), JsonValue::Str("https://evil.example.com/app.dmg".into())),
        ("asset_name".into(), JsonValue::Str("app.dmg".into())),
        ("version".into(), JsonValue::Str("v1.3.0".into())),
    ])
    .to_json_string();
    let (h, b) = http_post("/api/install-update", &bad_install);
    assert!(h.contains("400 Bad Request"));
    let err_res = parse_json(&b).unwrap();
    assert_eq!(err_res.get_bool("ok"), Some(false));

    let (h, html) = http_get("/");
    assert!(h.contains("200 OK"));
    assert!(html.contains(concat!("v", env!("CARGO_PKG_VERSION"))));
    assert!(html.contains("update-modal-backdrop"));
    assert!(html.contains("update-skip-btn"));
    assert!(html.contains("update-later-btn"));
    assert!(html.contains("update-install-btn"));

    let (h, css) = http_get("/styles.css");
    assert!(h.contains("200 OK"));
    assert!(css.contains(".update-modal"));

    let (h, js) = http_get("/app.js");
    assert!(h.contains("200 OK"));
    assert!(js.contains("oxide_skipped_version"));
    assert!(js.contains("checkForUpdates"));
}

#[test]
fn test_cli_watch_mode_single_and_multifile() {
    let bin = env!("CARGO_BIN_EXE_oxide-bridge");
    let base = std::env::temp_dir().join(format!("oxidebridge_watch_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();

    // 1. Single-file watch
    let in_rs = base.join("single.rs");
    let out_cpp = base.join("single.cpp");
    fs::write(&in_rs, "fn main() { println!(\"w1\"); }\n").unwrap();
    let st1 = std::process::Command::new(bin)
        .args([
            "watch",
            in_rs.to_str().unwrap(),
            out_cpp.to_str().unwrap(),
            "--verify",
            "--interval",
            "100",
            "--max-cycles",
            "2",
        ])
        .status()
        .unwrap();
    assert!(st1.success());
    assert!(out_cpp.is_file());

    // 2. Multi-file Rust watch
    let out_cpp_proj = base.join("out_cpp_proj");
    let st2 = std::process::Command::new(bin)
        .args([
            "watch",
            "examples/rust_multifile_project",
            out_cpp_proj.to_str().unwrap(),
            "--verify",
            "--interval",
            "100",
            "--max-cycles",
            "2",
        ])
        .status()
        .unwrap();
    assert!(st2.success());
    assert!(out_cpp_proj.join("CMakeLists.txt").is_file());
    assert!(out_cpp_proj.join("src").join("main.cpp").is_file());

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn test_toml_config_and_type_mappings() {
    use oxide_bridge::config::{parse_toml_config, NamingStyle};
    use oxide_bridge::{transpile_with_config, TranspileOptions};

    let toml_src = r#"
# OxideBridge project config
cpp_std = "c++23"
strict_safe_rust = true
naming_style = "idiomatic"
ignore_dirs = ["build", "target", "vendor"]

[type_mappings]
MyHandle = "u64"
"#;
    let cfg = parse_toml_config(toml_src).expect("TOML parse failed");
    assert_eq!(cfg.cpp_std, "c++23");
    assert!(cfg.strict_safe_rust);
    assert_eq!(cfg.naming_style, NamingStyle::Idiomatic);
    assert_eq!(cfg.ignore_dirs, vec!["build", "target", "vendor"]);
    assert_eq!(cfg.type_mappings.get("MyHandle").map(String::as_str), Some("u64"));

    let cpp_src = "MyHandle nextId(MyHandle curId) { return curId + 1; }\nint main() { return 0; }\n";
    let opts = TranspileOptions::from(&cfg);
    let res = transpile_with_config(cpp_src, Language::Cpp, Language::Rust, &opts).unwrap();
    assert!(res.code.contains("fn next_id(cur_id: u64) -> u64"), "got:\n{}", res.code);
}

#[test]
fn test_idiomatic_naming_bidirectional_and_multifile() {
    use oxide_bridge::config::NamingStyle;
    use oxide_bridge::project::{transpile_cpp_project_with_options, ProjectFile};
    use oxide_bridge::{transpile_with_config, TranspileOptions};

    let opts = TranspileOptions {
        naming_style: NamingStyle::Idiomatic,
        ..TranspileOptions::default()
    };

    // C++ -> Rust idiomatic
    let cpp_src = r#"
#include <iostream>
const int maxCount = 5;
struct user_profile { int userId; };
int computeTotal(user_profile p) { return p.userId + maxCount; }
int main() {
    user_profile u{10};
    std::cout << computeTotal(u) << "\n";
    return 0;
}
"#;
    let rs = transpile_with_config(cpp_src, Language::Cpp, Language::Rust, &opts).unwrap();
    assert!(rs.code.contains("const MAX_COUNT"), "got:\n{}", rs.code);
    assert!(rs.code.contains("struct UserProfile"), "got:\n{}", rs.code);
    assert!(rs.code.contains("fn compute_total("), "got:\n{}", rs.code);
    let rep = oxide_bridge::verifier::verify_equivalence(cpp_src, Language::Cpp, &rs.code, Language::Rust);
    assert!(rep.success, "C++->Rust idiomatic verify failed: {:?}", rep.error);

    // Rust -> C++ idiomatic
    let rs_src = r#"
const MAX_LIMIT: i32 = 1;
struct ItemEntry { item_count: i32 }
fn compute_sum(entry_val: ItemEntry) -> i32 { entry_val.item_count + MAX_LIMIT }
fn main() {
    let my_entry = ItemEntry { item_count: 41 };
    println!("{}", compute_sum(my_entry));
}
"#;
    let cpp = transpile_with_config(rs_src, Language::Rust, Language::Cpp, &opts).unwrap();
    assert!(cpp.code.contains("struct ItemEntry"), "got:\n{}", cpp.code);
    assert!(cpp.code.contains("computeSum("), "got:\n{}", cpp.code);
    assert!(cpp.code.contains("itemCount"), "got:\n{}", cpp.code);
    let rep2 = oxide_bridge::verifier::verify_equivalence(rs_src, Language::Rust, &cpp.code, Language::Cpp);
    assert!(rep2.success, "Rust->C++ idiomatic verify failed: {:?}", rep2.error);

    // Multi-file C++ -> Rust idiomatic
    let proj_files = vec![
        ProjectFile {
            path: "math_ops.h".into(),
            content: "#pragma once\nint addNumbers(int firstVal, int secondVal);\n".into(),
        },
        ProjectFile {
            path: "math_ops.cpp".into(),
            content: "#include \"math_ops.h\"\nint addNumbers(int firstVal, int secondVal) { return firstVal + secondVal; }\n".into(),
        },
        ProjectFile {
            path: "main.cpp".into(),
            content: "#include <iostream>\n#include \"math_ops.h\"\nint main() { std::cout << addNumbers(3, 4) << \"\\n\"; return 0; }\n".into(),
        },
    ];
    let proj_res = transpile_cpp_project_with_options("idiomatic_proj", &proj_files, &opts).unwrap();
    let main_rs = proj_res.files.iter().find(|f| f.path == "src/main.rs").unwrap();
    assert!(main_rs.content.contains("add_numbers("), "got:\n{}", main_rs.content);
    let proj_rep = oxide_bridge::verifier::verify_cpp_project_equivalence(&proj_files, &proj_res.files);
    assert!(proj_rep.success, "Multi-file idiomatic verify failed: {:?}", proj_rep.error);
}

#[test]
fn test_concurrency_atomics_threads_bidirectional() {
    let cpp_src = fs::read_to_string("examples/v1_3_features/concurrency_atomics.cpp").unwrap();
    let rs = oxide_bridge::transpile(&cpp_src, Language::Cpp, Language::Rust).unwrap();
    assert!(rs.code.contains("AtomicI32"), "got:\n{}", rs.code);
    assert!(rs.code.contains("std::thread::spawn"), "got:\n{}", rs.code);
    let rep = oxide_bridge::verifier::verify_equivalence(&cpp_src, Language::Cpp, &rs.code, Language::Rust);
    assert!(rep.success, "Atomics C++->Rust verify failed: {:?}", rep.error);

    // Rust Arc<Mutex<i32>> + thread::spawn -> C++
    let rs_src = r#"
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let val = Arc::new(Mutex::new(10));
    let v2 = Arc::clone(&val);
    let handle = thread::spawn(move || {
        let mut g = v2.lock().unwrap();
        *g += 32;
    });
    handle.join().unwrap();
    println!("{}", *val.lock().unwrap());
}
"#;
    let cpp = oxide_bridge::transpile(rs_src, Language::Rust, Language::Cpp).unwrap();
    assert!(cpp.code.contains("#include <thread>"), "got:\n{}", cpp.code);
    assert!(cpp.code.contains("#include <mutex>"), "got:\n{}", cpp.code);
    let rep2 = oxide_bridge::verifier::verify_equivalence(rs_src, Language::Rust, &cpp.code, Language::Cpp);
    assert!(rep2.success, "Concurrency Rust->C++ verify failed: {:?}", rep2.error);
}

#[test]
fn test_unit_test_conversion_bidirectional() {
    // C++ GTest/Catch2 -> Rust #[cfg(test)] #[test]
    let cpp_tests = fs::read_to_string("examples/v1_3_features/unit_tests_gtest.cpp").unwrap();
    let rs = oxide_bridge::transpile(&cpp_tests, Language::Cpp, Language::Rust).unwrap();
    assert!(rs.code.contains("#[cfg(test)]"), "got:\n{}", rs.code);
    assert!(rs.code.contains("#[test]"), "got:\n{}", rs.code);
    assert!(rs.code.contains("assert_eq!"), "got:\n{}", rs.code);

    // Compile and run generated Rust tests using rustc --test
    let tmp = std::env::temp_dir().join(format!("oxide_utest_rs_{}", std::process::id()));
    let _ = fs::create_dir_all(&tmp);
    let rs_file = tmp.join("tests.rs");
    let rs_bin = tmp.join(if cfg!(windows) { "tests.exe" } else { "tests" });
    fs::write(&rs_file, &rs.code).unwrap();
    let compile = std::process::Command::new("rustc")
        .args(["--test", rs_file.to_str().unwrap(), "-o", rs_bin.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(compile.status.success(), "rustc --test failed: {}", String::from_utf8_lossy(&compile.stderr));
    let run = std::process::Command::new(&rs_bin).output().unwrap();
    assert!(run.status.success(), "Rust unit tests failed");

    // Rust #[test] -> C++ TEST(...)
    let rs_tests = fs::read_to_string("examples/v1_3_features/unit_tests_rust.rs").unwrap();
    let cpp = oxide_bridge::transpile(&rs_tests, Language::Rust, Language::Cpp).unwrap();
    assert!(cpp.code.contains("TEST("), "got:\n{}", cpp.code);
    assert!(cpp.code.contains("EXPECT_EQ("), "got:\n{}", cpp.code);
    let cpp_file = tmp.join("tests.cpp");
    let cpp_bin = tmp.join(if cfg!(windows) { "tests_cpp.exe" } else { "tests_cpp" });
    fs::write(&cpp_file, &cpp.code).unwrap();
    let c_compile = std::process::Command::new("clang++")
        .args(["-std=c++20", "-O2", cpp_file.to_str().unwrap(), "-o", cpp_bin.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(c_compile.status.success(), "clang++ test failed: {}", String::from_utf8_lossy(&c_compile.stderr));
    let c_run = std::process::Command::new(&cpp_bin).output().unwrap();
    assert!(c_run.status.success(), "C++ unit tests failed");
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_ffi_bridge_generation_and_api() {
    let hdr = fs::read_to_string("examples/v1_3_features/ffi_bridge.h").unwrap();
    let rust_ffi = oxide_bridge::ffi::generate_rust_ffi_from_cpp_header(&hdr, Some("my_native")).unwrap();
    assert!(rust_ffi.contains("#[repr(C)]"), "got:\n{}", rust_ffi);
    assert!(rust_ffi.contains("#[link(name = \"my_native\")]"), "got:\n{}", rust_ffi);
    assert!(rust_ffi.contains("extern \"C\""), "got:\n{}", rust_ffi);
    assert!(rust_ffi.contains("pub fn safe_ffi_add("), "got:\n{}", rust_ffi);
    assert!(rust_ffi.contains("CString::new"), "got:\n{}", rust_ffi);

    let rs_src = fs::read_to_string("examples/v1_3_features/ffi_exports.rs").unwrap();
    let c_hdr = oxide_bridge::ffi::generate_c_header_from_rust(&rs_src, Some("EXPORTS_H")).unwrap();
    assert!(c_hdr.contains("#ifndef EXPORTS_H"), "got:\n{}", c_hdr);
    assert!(c_hdr.contains("typedef struct Point2D"), "got:\n{}", c_hdr);
    assert!(c_hdr.contains("int32_t fast_add(int32_t a, int32_t b);"), "got:\n{}", c_hdr);

    // Server /api/config & /api/ffi
    let req_cfg = b"GET /api/config HTTP/1.1\r\nHost: localhost\r\n\r\n";
    let resp_cfg = String::from_utf8_lossy(&oxide_bridge::server::handle_request_bytes(req_cfg)).into_owned();
    assert!(resp_cfg.contains("200 OK") && resp_cfg.contains("\"cpp_std\""));

    let body = oxide_bridge::json::JsonValue::Object(vec![
        ("code".into(), oxide_bridge::json::JsonValue::Str(rs_src)),
        ("to".into(), oxide_bridge::json::JsonValue::Str("h".into())),
    ])
    .to_json_string();
    let req_ffi = format!(
        "POST /api/ffi HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        body
    );
    let resp_ffi = String::from_utf8_lossy(&oxide_bridge::server::handle_request_bytes(req_ffi.as_bytes())).into_owned();
    assert!(resp_ffi.contains("200 OK") && resp_ffi.contains("fast_add"));
}

#[test]
fn test_multi_input_fuzz_bounds_and_sanitizers() {
    let cpp_src = fs::read_to_string("examples/v1_3_features/stdin_calc.cpp").unwrap();
    let rs = oxide_bridge::transpile(&cpp_src, Language::Cpp, Language::Rust).unwrap();
    let vopts = oxide_bridge::verifier::VerifyOptions {
        cpp_std: Some("c++20".to_string()),
        inputs: vec![("custom1".to_string(), "42\n".to_string())],
        fuzz_bounds: true,
        sanitizers: true,
        ..Default::default()
    };
    let rep = oxide_bridge::verifier::verify_equivalence_with_options(
        &cpp_src,
        Language::Cpp,
        &rs.code,
        Language::Rust,
        &vopts,
    );
    assert!(rep.success, "Multi-input / fuzz-bounds verify failed: {:?}", rep.error);
    assert_eq!(rep.case_results.len(), 7); // 1 custom + 6 boundary cases
    assert!(rep.case_results.iter().all(|c| c.passed));
    let san = rep.sanitizer_report.expect("sanitizer report missing");
    assert!(!san.cpp_sanitizer_message.is_empty());
    assert!(!san.miri_message.is_empty());
}

#[test]
fn test_quick_fix_analysis_and_apply_api() {
    let sample_rs = "fn main() {\n    let s = \"hi\".to_string().clone();\n    let v = unsafe { 1 + 2 };\n    println!(\"{} {}\", s, v);\n}\n";
    let q = oxide_bridge::analyzer::analyze_code(sample_rs, Language::Rust, true);
    assert!(!q.quick_fixes.is_empty(), "Expected quick_fixes");
    let clone_fix = q
        .quick_fixes
        .iter()
        .find(|f| f.rule_id == "redundant-clone")
        .expect("Expected redundant-clone quick_fix");

    let body = oxide_bridge::json::JsonValue::Object(vec![
        ("code".into(), oxide_bridge::json::JsonValue::Str(sample_rs.to_string())),
        ("line".into(), oxide_bridge::json::JsonValue::Number(clone_fix.line as f64)),
        ("original_snippet".into(), oxide_bridge::json::JsonValue::Str(clone_fix.original_snippet.clone())),
        ("suggested_fix".into(), oxide_bridge::json::JsonValue::Str(clone_fix.suggested_fix.clone())),
        ("lang".into(), oxide_bridge::json::JsonValue::Str("rust".to_string())),
        ("strict_safe".into(), oxide_bridge::json::JsonValue::Bool(true)),
    ])
    .to_json_string();
    let req = format!(
        "POST /api/apply-fix HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        body
    );
    let resp = String::from_utf8_lossy(&oxide_bridge::server::handle_request_bytes(req.as_bytes())).into_owned();
    assert!(resp.contains("200 OK"), "resp: {}", resp);
    assert!(resp.contains("\"ok\":true"), "resp: {}", resp);
    assert!(!resp.contains(".to_string().clone()"), "clone should be removed: {}", resp);
}

#[test]
fn test_source_map_diff_and_dependency_graph_api() {
    let cpp_src = "int add_vals(int a, int b) {\n    return a + b;\n}\nint main() {\n    return add_vals(2, 3);\n}\n";
    let res = oxide_bridge::transpile(cpp_src, Language::Cpp, Language::Rust).unwrap();
    assert!(!res.source_map.is_empty(), "Expected source_map entries");
    assert!(!res.ir_nodes.is_empty(), "Expected ir_nodes entries");
    assert!(res.source_map.iter().any(|e| e.ir_id == "fn:add_vals"));

    // /api/diff
    let diff_body = oxide_bridge::json::JsonValue::Object(vec![
        ("code".into(), oxide_bridge::json::JsonValue::Str("struct MyBox { int myVal; };\nint getVal(MyBox b) { return b.myVal; }\n".into())),
        ("from".into(), oxide_bridge::json::JsonValue::Str("cpp".into())),
        ("to".into(), oxide_bridge::json::JsonValue::Str("rust".into())),
        ("config_a".into(), oxide_bridge::json::JsonValue::Object(vec![
            ("naming_style".into(), oxide_bridge::json::JsonValue::Str("preserve".into())),
        ])),
        ("config_b".into(), oxide_bridge::json::JsonValue::Object(vec![
            ("naming_style".into(), oxide_bridge::json::JsonValue::Str("idiomatic".into())),
        ])),
    ])
    .to_json_string();
    let req_diff = format!(
        "POST /api/diff HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{}",
        diff_body.len(),
        diff_body
    );
    let resp_diff = String::from_utf8_lossy(&oxide_bridge::server::handle_request_bytes(req_diff.as_bytes())).into_owned();
    assert!(resp_diff.contains("200 OK") && resp_diff.contains("\"diff_lines\""), "{}", resp_diff);
    assert!(resp_diff.contains("get_val"), "{}", resp_diff);

    // /api/transpile-project with circular deps -> graph.edges[].is_cycle == true
    let proj_body = oxide_bridge::json::JsonValue::Object(vec![
        ("project_name".into(), oxide_bridge::json::JsonValue::Str("cyc_graph".into())),
        ("files".into(), oxide_bridge::json::JsonValue::Array(vec![
            oxide_bridge::json::JsonValue::Object(vec![
                ("path".into(), oxide_bridge::json::JsonValue::Str("a.h".into())),
                ("content".into(), oxide_bridge::json::JsonValue::Str("#pragma once\n#include \"b.h\"\nstruct A { int x; };\n".into())),
            ]),
            oxide_bridge::json::JsonValue::Object(vec![
                ("path".into(), oxide_bridge::json::JsonValue::Str("b.h".into())),
                ("content".into(), oxide_bridge::json::JsonValue::Str("#pragma once\n#include \"a.h\"\nstruct B { int y; };\n".into())),
            ]),
            oxide_bridge::json::JsonValue::Object(vec![
                ("path".into(), oxide_bridge::json::JsonValue::Str("main.cpp".into())),
                ("content".into(), oxide_bridge::json::JsonValue::Str("#include \"a.h\"\nint main() { return 0; }\n".into())),
            ]),
        ])),
    ])
    .to_json_string();
    let req_proj = format!(
        "POST /api/transpile-project HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{}",
        proj_body.len(),
        proj_body
    );
    let resp_proj = String::from_utf8_lossy(&oxide_bridge::server::handle_request_bytes(req_proj.as_bytes())).into_owned();
    assert!(resp_proj.contains("\"graph\"") && resp_proj.contains("\"is_cycle\":true"), "{}", resp_proj);

    // /api/diff with multi-file project payload (e.g., Scene sc(1); referencing another header)
    let multi_diff_body = oxide_bridge::json::JsonValue::Object(vec![
        ("project_name".into(), oxide_bridge::json::JsonValue::Str("multi_diff".into())),
        ("from".into(), oxide_bridge::json::JsonValue::Str("cpp".into())),
        ("files".into(), oxide_bridge::json::JsonValue::Array(vec![
            oxide_bridge::json::JsonValue::Object(vec![
                ("path".into(), oxide_bridge::json::JsonValue::Str("scene.h".into())),
                ("content".into(), oxide_bridge::json::JsonValue::Str("#pragma once\nstruct Scene { int sceneId; Scene(int id) : sceneId(id) {} };\n".into())),
            ]),
            oxide_bridge::json::JsonValue::Object(vec![
                ("path".into(), oxide_bridge::json::JsonValue::Str("main.cpp".into())),
                ("content".into(), oxide_bridge::json::JsonValue::Str("#include \"scene.h\"\nint main() { Scene sc(1); return sc.sceneId; }\n".into())),
            ]),
        ])),
        ("config_a".into(), oxide_bridge::json::JsonValue::Object(vec![
            ("naming_style".into(), oxide_bridge::json::JsonValue::Str("preserve".into())),
        ])),
        ("config_b".into(), oxide_bridge::json::JsonValue::Object(vec![
            ("naming_style".into(), oxide_bridge::json::JsonValue::Str("idiomatic".into())),
        ])),
    ])
    .to_json_string();
    let req_multi_diff = format!(
        "POST /api/diff HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{}",
        multi_diff_body.len(),
        multi_diff_body
    );
    let resp_multi_diff = String::from_utf8_lossy(&oxide_bridge::server::handle_request_bytes(req_multi_diff.as_bytes())).into_owned();
    assert!(resp_multi_diff.contains("\"ok\":true") && resp_multi_diff.contains("\"diff_lines\""), "{}", resp_multi_diff);
    assert!(resp_multi_diff.contains("scene_id"), "{}", resp_multi_diff);
}

#[test]
fn test_phase4_cli_pipe_and_packaging_assets() {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let bin = env!("CARGO_BIN_EXE_oxide-bridge");

    // 1. CLI pipe: transpile - --from cpp --to rust
    let mut child = Command::new(bin)
        .args(["transpile", "-", "--from", "cpp", "--to", "rust"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn oxide-bridge transpile -");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"int mul2(int x) { return x * 2; }\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("fn mul2(x: i32) -> i32"), "stdout: {}", stdout);

    // 2. CLI pipe: ffi - --to rust
    let mut ffi_child = Command::new(bin)
        .args(["ffi", "-", "--to", "rust"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn oxide-bridge ffi -");
    ffi_child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"int add_nums(int a, int b);\n")
        .unwrap();
    let ffi_out = ffi_child.wait_with_output().unwrap();
    assert!(ffi_out.status.success(), "stderr: {}", String::from_utf8_lossy(&ffi_out.stderr));
    let ffi_stdout = String::from_utf8_lossy(&ffi_out.stdout);
    assert!(ffi_stdout.contains("extern \"C\""), "ffi_stdout: {}", ffi_stdout);

    // 3. Packaging assets exist and are non-empty
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    for rel in [
        "packaging/homebrew/oxidebridge.rb",
        "packaging/scoop/oxidebridge.json",
        "packaging/winget/OxideBridge.OxideBridge.yaml",
        "packaging/winget/OxideBridge.OxideBridge.locale.en-US.yaml",
        "packaging/winget/OxideBridge.OxideBridge.installer.yaml",
    ] {
        let p = manifest_dir.join(rel);
        let meta = std::fs::metadata(&p).unwrap_or_else(|e| panic!("missing {}: {}", rel, e));
        assert!(meta.len() > 0, "empty asset {}", rel);
    }
}


#[test]
fn verify_nonzero_exit_codes_in_both_directions() {
    use oxide_bridge::project::ProjectFile;
    let cpp = "int main() { return 7; }";
    let rust = transpile_cpp_to_rust(cpp).unwrap();
    let matched = verifier::verify_equivalence(cpp, Language::Cpp, &rust, Language::Rust);
    assert!(matched.success, "{:?}", matched.error);
    let mismatch = verifier::verify_equivalence(&rust, Language::Rust, "int main(){return 8;}", Language::Cpp);
    assert!(mismatch.error.unwrap().contains("Exit code mismatch"));

    let file = |path: &str, content: &str| ProjectFile { path: path.into(), content: content.into() };
    let mut cpp_files = [
        file("main.cpp", "int result(); int main(){return result();}"),
        file("result.cpp", "int result(){return 7;}"),
    ];
    let rust_files = [
        file("src/main.rs", "mod result; fn main(){std::process::exit(result::value());}"),
        file("src/result.rs", "pub fn value() -> i32 { 7 }"),
    ];
    let report = verifier::verify_cpp_project_equivalence(&cpp_files, &rust_files);
    assert!(report.success, "{:?}", report.error);
    cpp_files[1].content = "int result(){return 0;}".into();
    let report = verifier::verify_rust_project_equivalence(&rust_files, &cpp_files, None);
    assert!(report.error.unwrap().contains("Exit code mismatch"));
}

#[test]
fn value_matches_and_native_expressions_have_concrete_output() {
    let source = "enum Role { Scout, Boss } fn bonus(r: Role) -> i32 { match r { Role::Scout => 3, Role::Boss => 12 } }";
    let cpp = transpile_rust_to_cpp(source).unwrap();
    assert!(cpp.contains("#include <stdexcept>") && cpp.contains("else throw std::logic_error"));
    let error = transpile("int f(int n, ...) { return va_arg(args, int); }", Language::Cpp, Language::Cpp).unwrap_err();
    assert_eq!(error.span.unwrap().line, 1);
    assert!(error.message.contains("va_arg"));
    let rust = transpile("fn values() -> [i32; 3] { [7; 3] }", Language::Rust, Language::Rust).unwrap();
    assert!(rust.code.contains("[7; 3]"), "{}", rust.code);
}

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

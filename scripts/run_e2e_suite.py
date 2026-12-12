#!/usr/bin/env python3
import pathlib
import subprocess
import sys
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent
EXE_EXT = ".exe" if sys.platform == "win32" else ""
BIN = ROOT / "target" / "release" / f"oxide-bridge{EXE_EXT}"


def run_cmd(cmd):
    return subprocess.run(cmd, capture_output=True, text=True)


def verify_suite(src_dir: pathlib.Path, out_dir: pathlib.Path, from_lang: str, to_lang: str):
    out_dir.mkdir(parents=True, exist_ok=True)
    ext = "*.rs" if from_lang == "rust" else "*.cpp"
    target_ext = "cpp" if to_lang == "cpp" else "rs"
    files = sorted(src_dir.glob(ext))
    results = []

    with tempfile.TemporaryDirectory(prefix="oxide_e2e_") as tmp:
        tmp_path = pathlib.Path(tmp)
        for src in files:
            out_file = out_dir / f"{src.stem}.{target_ext}"
            t0 = time.perf_counter()
            tr = run_cmd([str(BIN), "transpile", str(src), "-o", str(out_file), "--from", from_lang, "--to", to_lang])
            tr_ms = (time.perf_counter() - t0) * 1000.0
            if tr.returncode != 0:
                results.append((src.name, "TRANSPILE_FAIL", tr_ms, tr.stderr.strip()))
                continue

            orig_bin = tmp_path / f"{src.stem}_orig{EXE_EXT}"
            tgt_bin = tmp_path / f"{src.stem}_tgt{EXE_EXT}"

            if from_lang == "rust":
                c_orig = run_cmd(["rustc", "-O", str(src), "-o", str(orig_bin)])
                c_tgt = run_cmd(["clang++", "-std=c++20", "-O2", "-Wall", "-Wextra", str(out_file), "-o", str(tgt_bin)])
            else:
                c_orig = run_cmd(["clang++", "-std=c++20", "-O2", str(src), "-o", str(orig_bin)])
                c_tgt = run_cmd(["rustc", "-O", str(out_file), "-o", str(tgt_bin)])

            if c_orig.returncode != 0:
                results.append((src.name, "ORIG_COMPILE_FAIL", tr_ms, c_orig.stderr.strip()))
                continue
            if c_tgt.returncode != 0:
                results.append((src.name, "TGT_COMPILE_FAIL", tr_ms, c_tgt.stderr.strip()))
                continue

            r_orig = run_cmd([str(orig_bin)])
            r_tgt = run_cmd([str(tgt_bin)])
            if r_orig.returncode < 0 or r_orig.returncode != r_tgt.returncode:
                results.append((src.name, "RUNTIME_FAIL", tr_ms, f"exit {r_orig.returncode}/{r_tgt.returncode}: {r_tgt.stderr.strip()}"))
                continue

            if r_orig.stdout.replace("\r\n", "\n") == r_tgt.stdout.replace("\r\n", "\n"):
                results.append((src.name, "PASS", tr_ms, ""))
            else:
                results.append((src.name, "OUTPUT_MISMATCH", tr_ms, f"Expected:\n{r_orig.stdout}\nGot:\n{r_tgt.stdout}"))
    return results


def main():
    if not BIN.exists():
        print("Release binary not found. Building...")
        b = run_cmd(["cargo", "build", "--release"])
        if b.returncode != 0:
            print(b.stderr)
            sys.exit(1)

    suites = [
        ("Rust -> C++20", ROOT / "examples" / "rust_to_cpp", ROOT / "generated" / "cpp", "rust", "cpp"),
        ("Rust -> C++20 (Edge Cases)", ROOT / "examples" / "rust_edge_cases", ROOT / "generated" / "cpp_edge", "rust", "cpp"),
        ("Rust -> C++20 (Advanced Stdlib)", ROOT / "examples" / "rust_advanced_stdlib", ROOT / "generated" / "cpp_stdlib", "rust", "cpp"),
        ("Rust -> C++20 (Stress Tests)", ROOT / "examples" / "rust_stress_tests", ROOT / "generated" / "cpp_stress", "rust", "cpp"),
        ("C++ -> Rust", ROOT / "examples" / "cpp_to_rust", ROOT / "generated" / "rust", "cpp", "rust"),
    ]

    all_ok = True
    for title, src_dir, out_dir, fl, tl in suites:
        print(f"\n=== {title} ===")
        res = verify_suite(src_dir, out_dir, fl, tl)
        for name, status, ms, err in res:
            print(f"  [{status:16}] {name:35} ({ms:.2f} ms)")
            if status != "PASS":
                all_ok = False
                if err:
                    print(f"    -> {err}")

    if not all_ok:
        sys.exit(1)
    print("\nAll E2E transpilation, compilation, and execution checks PASSED!")


if __name__ == "__main__":
    main()

# OxideBridge

**English** | [Türkçe](README.tr.md)

**OxideBridge** is a fast, zero-dependency (pure Rust `std`), bidirectional (**C++20 ↔ Rust**) source-to-source transpiler and desktop studio application.

In addition to single-file **C++ ↔ Rust** transpilation, it supports **bidirectional multi-file project transpilation**: analyzing multi-file (`.h`, `.hpp`, `.cpp`) C++ projects—including circular header dependencies—to emit a compilable **Rust Cargo crate** (`Cargo.toml`, `src/main.rs`, `src/common.rs`, `src/<module>.rs`), and converting multi-file **Rust Cargo projects** into a modular **CMake C++17/20/23 project** (`CMakeLists.txt`, `include/oxide_common.h`, `include/oxide_mods/<module>.h`, `src/<module>.cpp`).

---

## Features

- **Zero External Dependencies**: The transpiler engine, `oxidebridge.toml` parser, diff engine, WASM ABI, embedded HTTP/JSON server, and PKZIP archiver are written purely in the Rust standard library (`std`).
- **Bidirectional Transpilation (C++ ↔ Rust)**:
  - **C++20 → Rust**: Classes, inheritance, `virtual`/`override`, CRTP templates, operator overloading, smart pointers (`unique_ptr`, `shared_ptr`), lambdas, STL containers & algorithms (`vector`, `map`, `set`, `unordered_set`, `deque`, `stack`, `priority_queue`, `optional`, `variant`, `tuple`, `ostringstream`), coroutines (`co_yield`), C variadic arguments, and automatic `mut` inference.
  - **Rust → C++17 / C++20 / C++23**: `Result<T, E>` & `?` error propagation, recursive `Box<T>` types, generic `struct`/`impl`/`fn` templates, closures & `fn(...)` pointers, `BTreeSet` / `HashSet` / `VecDeque` / `BinaryHeap` / `BTreeMap`, `struct` enum variants, `match` guards, range patterns, wrapping bitwise ops, and `type` aliases (with configurable target C++ standard).
  - **Concurrency & Unit Tests**: Maps `std::thread`, `std::mutex`, `std::lock_guard`, `std::unique_lock`, `std::atomic<T>` ↔ `std::thread::spawn`, `Arc<Mutex<T>>`, `Atomic*`; converts GoogleTest/Catch2 (`TEST`, `TEST_CASE`, `EXPECT_*`, `ASSERT_*`, `REQUIRE`) ↔ Rust `#[cfg(test)]` / `#[test]` / `assert*!`.
  - **Project Config (`oxidebridge.toml`) & Idiomatic Naming (`--idiomatic-names`)**: Auto-discovers `oxidebridge.toml` (`cpp_std`, `strict_safe_rust`, `naming_style`, `ignore_dirs`, `[type_mappings]`) and supports `--idiomatic-names` (`camelCase` ↔ `snake_case`, `SCREAMING_SNAKE_CASE`, `UpperCamelCase`) consistently across single and multi-file projects.
  - **FFI Bridge Generator (`oxide-bridge ffi`)**: Generates safe `#[repr(C)]` + `extern "C"` Rust wrappers from `.h`/`.hpp` headers, or C/C++-compatible `.h` headers from Rust `pub extern "C" fn` / `#[repr(C)]` sources.
- **Bidirectional Multi-File Projects**:
  - **C++ → Rust Crate**: Local `#include "..."` graph resolution, `#ifndef` / `#pragma once` guards, forward declarations, and circular dependency handling (`entity.h` ↔ `scene.h`). Splits each `.cpp` unit into its own Rust module, isolates `static` functions, and gathers `extern` globals & `inline` helpers into `src/common.rs`.
  - **Rust → CMake C++ Project**: Parses multi-file Rust crates (`Cargo.toml`, `src/*.rs`), resolves `mod` / `use` dependencies, and generates `CMakeLists.txt`, `include/oxide_common.h`, `include/oxide_mods/<module>.h`, and `src/<module>.cpp`.
  - Both directions support folder selection, drag-and-drop, and one-click **ZIP** export.
- **Advanced Equivalence Verification (`--verify`, `--inputs`, `--fuzz-bounds`, `--sanitizers`)**:
  - Compiles both source and target code with `clang++`/`g++` and `rustc`, compares `stdout` outputs and exit codes, and benchmarks compile time, runtime execution (`µs`), and binary size.
  - Supports multi-scenario stdin testing (`--inputs <file>`), automatic boundary fuzzing (`--fuzz-bounds`: `0`, `-1`, `1`, `INT_MAX`, `INT_MIN`, empty input), C++ ASan/UBSan (`--sanitizers` with graceful fallback), and optional `cargo miri` checks.
- **Code Quality Scoring, Quick-Fix & Formatting**:
  - **Safety & Modernity Analyzer**: Computes an `A+`–`D` quality grade with actionable **Quick-Fix** suggestions (`rule_id`, line, EN/TR message, one-click **Apply Fix** in the UI) for redundant `.clone()`, raw pointer loops, and `unsafe` blocks.
  - **Code Formatting**: Integrates with `rustfmt` and `clang-format` (manual or auto-format on transpile).
- **Interactive Studio UI, WASM Playground & IDE Extension**:
  - **Dual-Pane Studio**: Live Mode, Single/Multi-File modes, **Source Map** bidirectional cross-highlighting (`Source ↔ Target ↔ IR Inspector`), pure-SVG **Interactive Dependency Graph** (highlighting resolved circular dependencies), **Settings Diff** side-by-side comparison, Dark/Light themes, **English / Turkish** UI, and built-in GitHub Releases updater.
  - **WASM Live Playground (`playground/`)**: Zero-server browser playground powered by `wasm32-unknown-unknown` (`src/wasm.rs`, `scripts/build_wasm.sh`).
  - **VS Code / Antigravity Extension (`extensions/vscode/`)**: Transpile the active file or selection in-place via `oxide-bridge transpile -`.

---

## Architecture

```text
C++ Source (.h/.hpp/.cpp) ──▶ [Preprocessor, Lexer & Parser] ──┐
                                                                ├──▶ [Shared IR + Analysis Passes] ──┬──▶ [Rust Codegen]  ──▶ .rs / Cargo Crate
Rust Source (.rs)         ──▶ [Rust Lexer & Parser]          ──┘                                     └──▶ [C++ Codegen]   ──▶ .cpp / CMake Project
```

---

## Download & Installation

Download the pre-built package for your operating system from the [Releases](https://github.com/DttHiper/OxideBridge/releases) page.

### macOS (`OxideBridge.dmg`)

1. Download **`OxideBridge.dmg`** from the latest release and double-click to open it.
2. Drag **`OxideBridge.app`** into the **`Applications`** folder.
3. **First launch (macOS Gatekeeper)**: Since the app is ad-hoc signed without an Apple Developer certificate, **Right-click → Open** on `OxideBridge.app` in `Applications`, or run:
   ```bash
   xattr -cr /Applications/OxideBridge.app
   open /Applications/OxideBridge.app
   ```

### Windows (`OxideBridge-Windows-x64.zip`)

1. Download **`OxideBridge-Windows-x64.zip`** from the latest release.
2. Right-click the `.zip` file and choose **Extract All...** to any folder (keep the `examples` folder alongside `OxideBridge.exe`).
3. Double-click **`OxideBridge.exe`** to launch the desktop studio.
   - It starts its embedded local server silently in the background and opens as a standalone window; closing the window cleanly shuts down the background process.
   - Optionally right-click **`OxideBridge.exe` → Create Shortcut** to pin it to your Desktop or Start Menu.
4. **First launch (Windows SmartScreen)**: If SmartScreen shows a warning, click **More info** → **Run anyway**.
5. **CLI usage *(optional)***: The archive also includes **`oxide-bridge.exe`** for PowerShell or CMD:
   ```powershell
   .\oxide-bridge.exe transpile examples\cpp_to_rust\01_basics_and_math.cpp -o out.rs
   .\oxide-bridge.exe ui --open
   ```
6. **Compile & Verify (`--verify`) *(optional)***: Transpilation works with zero setup. To use automatic compilation & output verification, install `rustc` ([rustup.rs](https://rustup.rs)) and a C++20 compiler (`clang++` or `g++`).

---

## Building from Source

### Requirements

- **Rust 1.80+** (`rustc` and `cargo`)
- **C++20 Compiler** (`clang++` or `g++` — only needed for `--verify` and integration tests)
- **Python 3** *(optional — for the E2E verification script)*

### Build & Test

```bash
git clone https://github.com/DttHiper/OxideBridge.git
cd OxideBridge
cargo build --release
cargo test
```

To run the full E2E suite:

```bash
python3 scripts/run_e2e_suite.py
```

---

## Usage

### Web UI

```bash
./target/release/oxide-bridge ui --open
# or
make ui
```

### Packaging Desktop Apps

```bash
make app          # macOS: OxideBridge.app
make dmg          # macOS: OxideBridge.dmg
make win          # Windows x64: OxideBridge-Windows-x64.zip (requires mingw-w64 + x86_64-pc-windows-gnu)
make release-all  # Build both macOS and Windows packages
```

To package directly on Windows (PowerShell):

```powershell
.\desktop\windows\build_win.ps1
```

### Package Managers & Linux

- **macOS (Homebrew)**: Formula template in [`packaging/homebrew/oxidebridge.rb`](packaging/homebrew/oxidebridge.rb)
- **Windows (Scoop / Winget)**: Manifests in [`packaging/scoop/oxidebridge.json`](packaging/scoop/oxidebridge.json) and [`packaging/winget/`](packaging/winget/)
- **Linux (`.deb` / `.AppImage`)**: Built by the release workflow (`.github/workflows/release.yml`)

### Browser WASM Playground

Build the zero-dependency `wasm32-unknown-unknown` module and serve `playground/`:

```bash
bash scripts/build_wasm.sh
python3 -m http.server -d playground 8080
```

### Command-Line Interface (CLI)

```bash
# C++ -> Rust (with timing stats and idiomatic naming)
./target/release/oxide-bridge transpile examples/cpp_to_rust/01_basics_and_math.cpp -o out.rs --idiomatic-names --stats

# Pipe stdin -> stdout (logs to stderr)
cat examples/cpp_to_rust/01_basics_and_math.cpp | ./target/release/oxide-bridge transpile - --from cpp --to rust

# Rust -> C++20 with equivalence, boundary fuzzing, and sanitizer verification
./target/release/oxide-bridge verify examples/v1_3_features/stdin_calc.cpp --fuzz-bounds --sanitizers
./target/release/oxide-bridge transpile examples/rust_to_cpp/01_basics_and_math.rs -o out.cpp --verify

# Generate FFI bindings (C++ .h <-> Rust #[repr(C)] / extern "C")
./target/release/oxide-bridge ffi examples/v1_3_features/ffi_bridge.h --to rust -o ffi_wrapper.rs
./target/release/oxide-bridge ffi examples/v1_3_features/ffi_exports.rs --to h -o ffi_exports.h

# Batch directory transpilation (supports --cpp-std c++17|c++20|c++23)
./target/release/oxide-bridge batch examples/rust_to_cpp generated/cpp --to cpp --cpp-std c++20 --verify
./target/release/oxide-bridge batch examples/cpp_to_rust generated/rust --to rust --verify

# Watch a file or directory and auto-transpile on changes
./target/release/oxide-bridge watch examples/cpp_to_rust/01_basics_and_math.cpp out.rs --to rust --verify

# Inspect Intermediate Representation (IR)
./target/release/oxide-bridge dump-ir examples/cpp_to_rust/01_basics_and_math.cpp
```

---

## Project Structure

```text
OxideBridge/
├── Cargo.toml                  # Crate & binary definitions (v1.3.0)
├── build.rs                    # Windows icon & version resource embedding
├── Makefile                    # Build, test, UI, and packaging targets
├── .github/workflows/          # Release (macOS/Windows/Linux) & WASM Playground workflows
├── src/                        # Transpiler engine, IR, passes, config, diff, ffi, sourcemap, wasm, analyzer, server, verifier
├── ui/                         # Embedded web studio UI (EN / TR)
├── playground/                 # Static WebAssembly Live Playground
├── extensions/vscode/          # Lightweight VS Code / Antigravity extension
├── packaging/                  # Homebrew, Scoop, and Winget manifests
├── desktop/
│   ├── macos/                  # macOS WKWebView app & DMG scripts
│   └── windows/                # Windows x64 desktop app & ZIP scripts
├── examples/                   # Single-file, STL, v1.3 features, stress-test (v1–v3), and multi-file projects
├── tests/                      # Integration & E2E verification tests
└── scripts/                    # Python E2E suite & WASM build script
```

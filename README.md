# OxideBridge

**English** | [Türkçe](README.tr.md)

**OxideBridge** is a fast, zero-dependency (pure Rust `std`), bidirectional (**C++20 ↔ Rust**) source-to-source transpiler and desktop studio application.

In addition to single-file **C++ ↔ Rust** transpilation, it analyzes multi-file (`.h`, `.hpp`, `.cpp`) C++ projects and folder trees—including circular header dependencies—and emits a compilable, modular **Rust Cargo crate** (`Cargo.toml`, `src/main.rs`, `src/common.rs`, `src/<module>.rs`).

---

## Features

- **Zero External Dependencies**: The transpiler engine, embedded HTTP/JSON server, and PKZIP archiver are written purely in the Rust standard library (`std`).
- **Bidirectional Transpilation (C++20 ↔ Rust)**:
  - **C++20 → Rust**: Classes, inheritance, `virtual`/`override`, CRTP templates, operator overloading, smart pointers (`unique_ptr`, `shared_ptr`), lambdas, STL containers & algorithms (`vector`, `map`, `set`, `unordered_set`, `deque`, `stack`, `priority_queue`, `optional`, `variant`, `tuple`, `ostringstream`), coroutines (`co_yield`), C variadic arguments, and automatic `mut` inference.
  - **Rust → C++20**: `Result<T, E>` & `?` error propagation, recursive `Box<T>` types, generic `struct`/`impl`/`fn` templates, closures & `fn(...)` pointers, `BTreeSet` / `HashSet` / `VecDeque` / `BinaryHeap` / `BTreeMap`, `struct` enum variants, `match` guards, range patterns, wrapping bitwise ops, and `type` aliases.
- **Multi-File C++ → Rust Crate**:
  - Local `#include "..."` graph resolution, `#ifndef` / `#pragma once` guards, forward declarations, and circular dependency handling (`entity.h` ↔ `scene.h`).
  - Splits each `.cpp` unit into its own Rust module, isolates `static` functions, gathers `extern` globals & `inline` helpers into `src/common.rs`, and exports as a one-click **ZIP** archive.
- **Automatic Equivalence Verification (`--verify`)**: Compiles both source and target code with `clang++`/`g++` and `rustc`, then compares `stdout` outputs.
- **macOS & Windows Desktop Studio (EN / TR)**:
  - Native `OxideBridge.app` / `OxideBridge.dmg` for macOS and portable `OxideBridge.exe` / `OxideBridge-Windows-x64.zip` for Windows (x64).
  - Split syntax-highlighted editor, Single/Multi-File mode, drag-and-drop, IR Inspector, Batch Transpiler, Dark/Light theme, and **English / Turkish** UI language switcher (English by default).

---

## Architecture

```text
C++ Source (.h/.hpp/.cpp) ──▶ [Preprocessor, Lexer & Parser] ──┐
                                                                ├──▶ [Shared IR + Analysis Passes] ──┬──▶ [Rust Codegen]  ──▶ .rs / Crate
Rust Source (.rs)         ──▶ [Rust Lexer & Parser]          ──┘                                     └──▶ [C++20 Codegen] ──▶ .cpp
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

### Command-Line Interface (CLI)

```bash
# C++ -> Rust
./target/release/oxide-bridge transpile examples/cpp_to_rust/01_basics_and_math.cpp -o out.rs

# Rust -> C++20 with automatic compile & stdout verification
./target/release/oxide-bridge transpile examples/rust_to_cpp/01_basics_and_math.rs -o out.cpp --verify

# Batch directory transpilation
./target/release/oxide-bridge batch examples/rust_to_cpp generated/cpp --to cpp --verify
./target/release/oxide-bridge batch examples/cpp_to_rust generated/rust --to rust --verify

# Inspect Intermediate Representation (IR)
./target/release/oxide-bridge dump-ir examples/cpp_to_rust/01_basics_and_math.cpp
```

---

## Project Structure

```text
OxideBridge/
├── Cargo.toml                  # Crate & binary definitions
├── build.rs                    # Windows icon & version resource embedding
├── Makefile                    # Build, test, UI, and packaging targets
├── .github/workflows/          # Automated macOS & Windows GitHub Release workflow
├── src/                        # Transpiler engine, IR, passes, server, and verifier
├── ui/                         # Embedded web studio UI (EN / TR)
├── desktop/
│   ├── macos/                  # macOS WKWebView app & DMG scripts
│   └── windows/                # Windows x64 desktop app & ZIP scripts
├── examples/                   # Single-file, STL, stress, and multi-file example projects
├── tests/                      # Integration & E2E verification tests
└── scripts/                    # Python E2E verification suite
```

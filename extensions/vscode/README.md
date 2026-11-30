# OxideBridge VS Code / Antigravity Extension

Transpile C++ ↔ Rust code selections, active files, and FFI headers directly inside VS Code or Antigravity using your local `oxide-bridge` CLI (`oxide-bridge transpile -`).

## Commands

- **OxideBridge: Transpile Selection (C++ <-> Rust)** (`Cmd+Alt+O` / `Ctrl+Alt+O`)
- **OxideBridge: Transpile Active File (C++ <-> Rust)**
- **OxideBridge: Generate FFI Bridge**

## Settings

- `oxidebridge.binaryPath`: Path to `oxide-bridge` (default: `oxide-bridge`)
- `oxidebridge.cppStd`: Target C++ standard (`c++17`, `c++20`, `c++23`)
- `oxidebridge.idiomaticNames`: Enable `--idiomatic-names` casing conversion

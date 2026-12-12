# OxideBridge

[![Sürüm](https://img.shields.io/github/v/release/DttHiper/OxideBridge?style=flat-square&color=fb923c&label=s%C3%BCr%C3%BCm)](https://github.com/DttHiper/OxideBridge/releases)
[![Lisans: MIT](https://img.shields.io/badge/Lisans-MIT-38bdf8?style=flat-square)](LICENSE)
[![Sıfır Bağımlılık](https://img.shields.io/badge/ba%C4%9F%C4%B1ml%C4%B1l%C4%B1k-s%C4%B1f%C4%B1r%20(saf%20Rust%20std)-10b981?style=flat-square)](Cargo.toml)
[![Platformlar](https://img.shields.io/badge/platformlar-macOS%20%7C%20Windows-a78bfa?style=flat-square)](https://github.com/DttHiper/OxideBridge/releases)
[![İndirmeler](https://img.shields.io/github/downloads/DttHiper/OxideBridge/total?style=flat-square&color=0ea5e9&label=indirme)](https://github.com/DttHiper/OxideBridge/releases)

[English](README.md) | **Türkçe**

**OxideBridge**, harici bağımlılığı olmayan (yalnızca Rust `std` tabanlı), hızlı ve çift yönlü (**C++20 ↔ Rust**) bir kaynak kod dönüştürücü (transpiler) ve masaüstü stüdyo uygulamasıdır.

Tek dosya **C++ ↔ Rust** çevirisinin yanı sıra **çift yönlü çoklu dosya proje dönüşümünü** destekler: çoklu dosya (`.h`, `.hpp`, `.cpp`) C++ projelerini döngüsel başlık bağımlılıklarıyla birlikte çözümleyip derlenebilir bir **Rust Cargo projesine** (`Cargo.toml`, `src/main.rs`, `src/common.rs`, `src/<modül>.rs`) dönüştürür; çoklu dosya **Rust Cargo projelerini** ise modüler bir **CMake C++17/20/23 projesine** (`CMakeLists.txt`, `include/oxide_common.h`, `include/oxide_mods/<modül>.h`, `src/<modül>.cpp`) çevirir.

---

## Özellikler

- **Sıfır Harici Bağımlılık**: Dönüştürücü motoru, `oxidebridge.toml` / `compile_commands.json` / `CMakeLists.txt` ayrıştırıcıları, auto-heal döngüsü, geçiş denetleyicisi, hibrit üretici, diff motoru, gömülü HTTP/JSON sunucusu ve ZIP arşivleyici yalnızca Rust `std` ile yazılmıştır.
- **Çift Yönlü Dönüşüm (C++ ↔ Rust)**:
  - **C++20 → Rust**: Sınıflar, kalıtım, `virtual`/`override`, CRTP şablonları, operatör aşırı yükleme, akıllı işaretçiler (`unique_ptr`, `shared_ptr`), lambdalar, STL konteyner/algoritmaları (`vector`, `map`, `set`, `unordered_set`, `deque`, `stack`, `priority_queue`, `optional`, `variant`, `tuple`, `ostringstream`), korutinler (`co_yield`), C variadic argümanlar ve otomatik `mut` çıkarımı.
  - **İstisna (`try / catch / throw`) ↔ `Result<T, OxideError>`**: C++ `try / catch / throw` bloklarını (`std::runtime_error`, `std::invalid_argument`, `std::out_of_range`, `std::logic_error` ve özel hata sınıfları) otomatik olarak `enum OxideError`, `Result<T, OxideError>`, `?` yayılımı ve `match` kollarına çevirir. İsteğe bağlı `--cpp-exceptions` bayrağı Rust `Result<T, E>` / `?` akışını C++ `try / catch` / `throw` bloklarına dönüştürür.
  - **Sıfır Kopyalama ve Ömür Çıkarımı (`&str`, `&[T]`, `Cow<'a, str>`)**: Salt okunur `const std::string&`, `std::string_view`, `const std::vector<T>&` ve `std::span<const T>` parametrelerini analiz ederek gereksiz klonlama yerine `&str`, `&[T]`, `'a` ömrü ve `Cow<'a, str>` üretir.
  - **CMake ve `compile_commands.json` Ön-İşlemcisi**: Proje kökündeki `compile_commands.json` ve `CMakeLists.txt` dosyalarından `-D` makro tanımlarını ve `-I` başlık yollarını (`include_directories`, `target_include_directories`, `add_compile_definitions`) otomatik okuyup `#if` / `#elif` direktiflerini değerlendirir.
  - **Rust → C++17 / C++20 / C++23**: `Result<T, E>` ve `?` hata yayılımı, özyinelemeli `Box<T>` yapıları, jenerik `struct`/`impl`/`fn` şablonları, `closure` ve `fn(...)` işaretçileri, `BTreeSet` / `HashSet` / `VecDeque` / `BinaryHeap` / `BTreeMap`, `struct` enum varyantları, `match` guard'ları, aralık desenleri, sarmalayan (wrapping) bit işlemleri ve `type` takma adları (seçilebilir hedef C++ standardı ile).
  - **Eşzamanlılık ve Birim Testleri**: `std::thread`, `std::mutex`, `std::lock_guard`, `std::unique_lock`, `std::atomic<T>` ↔ `std::thread::spawn`, `Arc<Mutex<T>>`, `Atomic*` eşlemesi; GoogleTest/Catch2 (`TEST`, `TEST_CASE`, `EXPECT_*`, `ASSERT_*`, `REQUIRE`) ↔ Rust `#[cfg(test)]` / `#[test]` / `assert*!` dönüşümü.
  - **Proje Yapılandırması (`oxidebridge.toml`) ve İdiyomatik İsimlendirme (`--idiomatic-names`)**: Proje kökündeki `oxidebridge.toml` dosyasını (`cpp_std`, `strict_safe_rust`, `naming_style`, `ignore_dirs`, `[type_mappings]`) otomatik okur; `--idiomatic-names` ile `camelCase` ↔ `snake_case`, `SCREAMING_SNAKE_CASE`, `UpperCamelCase` dönüşümünü tek/çoklu dosyada tutarlı uygular.
  - **FFI Köprü Üretici (`oxide-bridge ffi`)**: `.h`/`.hpp` başlıklarından güvenli `#[repr(C)]` + `extern "C"` Rust sarmalayıcıları veya Rust `pub extern "C" fn` / `#[repr(C)]` kodlarından C/C++ `.h` başlıkları üretir.
- **Çift Yönlü Çoklu Dosya Projeleri**:
  - **C++ → Rust Crate**: Yerel `#include "..."` grafiği, `#ifndef` / `#pragma once` guard, forward declaration ve döngüsel bağımlılık (`entity.h` ↔ `scene.h`) desteği. Her `.cpp` dosyasını ayrı bir Rust modülüne ayırır, `static` fonksiyonları izole eder ve `extern` global / `inline` yardımcıları `src/common.rs` içinde toplar.
  - **Rust → CMake C++ Projesi**: Çoklu dosya Rust projelerini (`Cargo.toml`, `src/*.rs`) ve `mod` / `use` bağımlılıklarını çözümleyerek `CMakeLists.txt`, `include/oxide_common.h`, `include/oxide_mods/<modül>.h` ve `src/<modül>.cpp` dosyalarını üretir.
  - Her iki yön de klasör seçimi, sürükle-bırak ve tek tıkla **ZIP** dışa aktarmayı destekler.
- **Gelişmiş Eşdeğerlik Doğrulama ve Otomatik Onarım (`--verify`, `--auto-heal`, `--inputs`, `--fuzz-bounds`, `--sanitizers`)**:
  - Kaynak ve hedef kodu `clang++`/`g++` ve `rustc` ile derleyip `stdout` ile çıkış kodlarını karşılaştırır; derleme/çalışma süresi (`µs`) ve ikili dosya boyutunu kıyaslar.
  - Tek dosya ve proje doğrulamasında aynı çıktıyı üreten iki programın eşit, sıfır dışı çıkış kodları da kabul edilir. Sinyalle sonlanan süreçler doğrulamayı geçemez.
  - **`--auto-heal`**: Doğrulama hatasında `rustc` / `clang++` `stderr` çıktısını ayrıştırır; yaygın ödünç alma, ömür, `mut` ve sayısal dönüşüm hataları için deterministik düzeltmeleri (en fazla 3 deneme) uygular ve yapılan onarımları CLI ile arayüzde özetler.
  - **`--git-diff [ref]`**: `batch` ve `verify` komutlarında yalnızca değişen `.cpp`/`.h`/`.rs` dosyalarını (ve değişen başlıklara bağlı modülleri) artımlı olarak yeniden dönüştürür.
  - `--inputs <dosya>` ile çoklu `stdin` senaryolarını, `--fuzz-bounds` ile sınır değerleri (`0`, `-1`, `1`, `INT_MAX`, `INT_MIN`, boş girdi), `--sanitizers` ile C++ ASan/UBSan ve opsiyonel `cargo miri` kontrollerini çalıştırır.
- **Geçiş Denetimi ve Kademeli Hibrit Projeler (`audit`, `hybrid`)**:
  - **`oxide-bridge audit <yol>`**: Dönüştürmeden önce C++ veya Rust klasörünü tarar; dosya başına `0–100` uyumluluk skoru, tahmini zorluk (Düşük/Orta/Yüksek) ve riskli yapıları (makrolar, template metaprogramming, işaretçi aritmetiği, `unsafe`) CLI tablosu, `--json` ve Stüdyo **Denetim** sekmesinde raporlar.
  - **`oxide-bridge hybrid <proje> --convert <modüller>`**: Seçilen `.cpp`/`.h` modüllerini Rust `staticlib`'e dönüştürür, kalan C++ modülleriyle `extern "C"` FFI köprü başlıklarını otomatik üretir ve ortak `Cargo.toml` + `CMakeLists.txt` oluşturur.
- **Kalite Puanlama, Quick-Fix ve Biçimlendirme**:
  - **Güvenlik ve Modernlik Analizörü**: `A+`–`D` kalite puanının yanında gereksiz `.clone()`, ham işaretçi döngüleri ve `unsafe` blokları için tek tıkla uygulanabilir **Quick-Fix** önerileri sunar.
  - **Kod Biçimlendirme**: Sistemde mevcutsa `rustfmt` ve `clang-format` ile tek tıkla veya otomatik biçimlendirme yapar.
- **Etkileşimli Stüdyo (v1.6.1 — Graphite Workbench)**:
  - **Daraltılabilir Stüdyo Kenar Çubuğu ve Grafit Palet**: `Studio` / `Analysis` gruplu gezinme, `⌘B` ile daraltılabilen kenar çubuğu (dar pencerelerde otomatik daralma), düz geometrik OxideBridge logosu, yüksek kontrastlı Grafit Koyu/Açık temalar, `⌘K` **Komut Paleti**, native `<dialog>` pencereler ve tablo-hizalı mikrosaniye telemetrisi.
  - **Konteyner Duyarlı Bölünmüş Çalışma Alanı**: Sürüklenebilir bölünmüş paneller, 16px hassas köprü cetveli, daraltıldığında taşmayan container-query panel başlıkları ve Satır Eşleme (`Kaynak ↔ Hedef ↔ IR İnceleyici`).
  - **Tam Stüdyo Araçları**: Canlı Mod, Tek/Çoklu Dosya modu, **Açıklama Modu (Explain)** (EN/TR baloncuklar), **Denetim (Audit)** sekmesi, **Kıyaslama ve Örnek Gezgini** (ızgaralı saf SVG yatay çubuk grafikler), eğrisel Bézier **Etkileşimli Bağımlılık Grafiği**, **Ayarlar Arası Diff** (renkli `−`/`+` işaretleri, satır içi fark vurgusu, daraltılabilir değişmeyen bloklar, simetrik bölünmüş görünüm, Katı Güvenlik `#![forbid(unsafe_code)]` kod üretimi, `C++ İstisnaları` önayarı ve yöne duyarlı varsayılanlar), **İngilizce / Türkçe** arayüz ve GitHub Releases güncelleyici.

---

## Mimari

```text
C++ Kaynak (.h/.hpp/.cpp) ──▶ [Preprocessor, Lexer & Parser] ──┐
                                                                ├──▶ [Ortak IR + Analiz Geçişleri] ──┬──▶ [Rust Üretici] ──▶ .rs / Cargo Crate
Rust Kaynak (.rs)         ──▶ [Rust Lexer & Parser]          ──┘                                     └──▶ [C++ Üretici]  ──▶ .cpp / CMake Projesi
```

---

## İndirme ve Kurulum

Kaynak koddan derlemeden kullanmak için [Releases](https://github.com/DttHiper/OxideBridge/releases) sayfasından işletim sisteminize uygun paketi indirin.

### macOS (`OxideBridge.dmg`)

v1.6.1 Universal 2 paketi Apple Silicon ve Intel Mac’leri destekler. Başlangıç mesajları sistem dili Türkçeyse Türkçe, diğer durumlarda İngilizce gösterilir.

1. En güncel sürümden **`OxideBridge.dmg`** dosyasını indirin ve çift tıklayarak açın.
2. **`OxideBridge.app`** simgesini **`Applications`** klasörüne sürükleyin.
3. **İlk açılışta Gatekeeper uyarısı çıkarsa**: `Applications` içinde `OxideBridge.app` üzerine **sağ tıklayıp → Aç (Open)** seçeneğini onaylayın veya Terminal'de çalıştırın:
   ```bash
   xattr -cr /Applications/OxideBridge.app
   open /Applications/OxideBridge.app
   ```

### Windows (`OxideBridge-Windows-x64.zip`)

1. En güncel sürümden **`OxideBridge-Windows-x64.zip`** dosyasını indirin.
2. `.zip` dosyasına sağ tıklayıp **Tümünü Ayıkla (Extract All)** ile istediğiniz bir klasöre çıkarın (`examples` klasörünü `OxideBridge.exe` ile aynı dizinde bırakın).
3. **`OxideBridge.exe`** dosyasına çift tıklayarak uygulamayı başlatın.
   - Uygulama gömülü sunucusunu arka planda sessizce başlatır ve bağımsız pencere olarak açılır; pencere kapatıldığında arka plan işlemi de sonlanır.
   - İsterseniz sağ tıklayıp **Kısayol Oluştur** ile Masaüstüne veya Başlat Menüsüne sabitleyebilirsiniz.
4. **İlk açılışta Windows SmartScreen uyarısı çıkarsa**: **Ek bilgi (More info)** → **Yine de çalıştır (Run anyway)** seçeneğini tıklayın.
5. **CLI kullanımı *(isteğe bağlı)***: Paket içindeki `oxide-bridge.exe` PowerShell veya CMD üzerinden doğrudan çalıştırılabilir:
   ```powershell
   .\oxide-bridge.exe transpile examples\cpp_to_rust\01_basics_and_math.cpp -o out.rs
   .\oxide-bridge.exe ui --open
   ```
6. **Doğrula (`--verify`) özelliği *(isteğe bağlı)***: Dönüştürme işlemi ek kurulum gerektirmez. Otomatik derleme ve çıktı doğrulaması için sistemde `rustc` ([rustup.rs](https://rustup.rs)) ve bir C++20 derleyicisi (`clang++` veya `g++`) bulunmalıdır.

---

## Kaynak Koddan Derleme

### Gereksinimler

- **Rust 1.80+** (`rustc` ve `cargo`)
- **C++20 Derleyici** (`clang++` veya `g++` — yalnızca `--verify` ve entegrasyon testleri için)
- **Python 3 ve clang++** (Python E2E betiği için)

### Derleme ve Test

```bash
git clone https://github.com/DttHiper/OxideBridge.git
cd OxideBridge
cargo build --release
cargo test
```

E2E doğrulama paketini çalıştırmak için:

```bash
python3 scripts/run_e2e_suite.py
```

---

## Kullanım

### Web Arayüzü

```bash
./target/release/oxide-bridge ui --open
# veya
make ui
```

### Masaüstü Paketlerini Oluşturma

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin  # macOS
make app          # macOS: OxideBridge.app
make dmg          # macOS: OxideBridge.dmg
make win          # Windows x64: OxideBridge-Windows-x64.zip (mingw-w64 + x86_64-pc-windows-gnu)
make release-all  # Her iki platform paketini oluşturur
```

Windows üzerinde doğrudan paketlemek için (PowerShell):

```powershell
.\desktop\windows\build_win.ps1
```

### Paket Yöneticileri

- **macOS (Homebrew)**: [`packaging/homebrew/oxidebridge.rb`](packaging/homebrew/oxidebridge.rb)
- **Windows (Scoop / Winget)**: [`packaging/scoop/oxidebridge.json`](packaging/scoop/oxidebridge.json) ve [`packaging/winget/`](packaging/winget/)

Windows manifestlerindeki SHA-256 ve dosya yolları v1.6.1 ZIP paketine aittir. Yeni sürümde iki özeti de dağıtılan ZIP üzerinden yenileyin.

### Komut Satırı (CLI)

```bash
# C++ -> Rust (zamanlama istatistikleri ve idiyomatik isimlendirmeyle)
./target/release/oxide-bridge transpile examples/cpp_to_rust/01_basics_and_math.cpp -o out.rs --idiomatic-names --stats

# Pipe stdin -> stdout (loglar stderr'e yazılır)
cat examples/cpp_to_rust/01_basics_and_math.cpp | ./target/release/oxide-bridge transpile - --from cpp --to rust

# Eşdeğerlik, otomatik onarım, sınır değerleri ve sanitizer kontrolleri
./target/release/oxide-bridge verify examples/v1_3_features/stdin_calc.cpp --fuzz-bounds --sanitizers --auto-heal
./target/release/oxide-bridge transpile examples/rust_to_cpp/01_basics_and_math.rs -o out.cpp --verify --cpp-exceptions

# Geçiş hazırlık ve risk denetimi (tablo veya --json)
./target/release/oxide-bridge audit examples/v1_4_features
./target/release/oxide-bridge audit examples/v1_4_features --json

# Kademeli hibrit C++ + Rust proje üretimi
./target/release/oxide-bridge hybrid examples/v1_4_features/hybrid_calc --convert math_core -o generated/hybrid_calc

# FFI bağlayıcı üretimi (C++ .h <-> Rust #[repr(C)] / extern "C")
./target/release/oxide-bridge ffi examples/v1_3_features/ffi_bridge.h --to rust -o ffi_wrapper.rs
./target/release/oxide-bridge ffi examples/v1_3_features/ffi_exports.rs --to h -o ffi_exports.h

# Toplu klasör çevirisi ve git-diff artımlı mod
./target/release/oxide-bridge batch examples/rust_to_cpp generated/cpp --to cpp --cpp-std c++20 --verify
./target/release/oxide-bridge batch examples/cpp_to_rust generated/rust --to rust --git-diff HEAD~1 --verify

# Dosya veya klasör değişikliklerini izleyip otomatik dönüştürme
./target/release/oxide-bridge watch examples/cpp_to_rust/01_basics_and_math.cpp out.rs --to rust --verify

# Ara Temsil (IR) çıktısı
./target/release/oxide-bridge dump-ir examples/cpp_to_rust/01_basics_and_math.cpp
```

---

## Proje Yapısı

```text
OxideBridge/
├── Cargo.toml                  # Paket ve ikili dosya tanımları (v1.6.1)
├── LICENSE                     # MIT Lisansı
├── build.rs                    # Windows simge ve sürüm kaynağı gömme
├── Makefile                    # Derleme, test ve paketleme hedefleri
├── .github/workflows/          # Release iş akışı (macOS & Windows)
├── src/                        # Motor, IR, geçişler (exceptions, lifetimes), build_meta, auto_heal, audit, hybrid, git_diff, explain, sunucu, doğrulayıcı
│   └── verifier/execution.rs    # Süreç çalıştırma ve sonuç karşılaştırma
├── ui/                         # Graphite Workbench Stüdyo arayüzü (EN / TR, ⌘K Komut Paleti, ⌘B Kenar Çubuğu, Denetim, Açıklama, Kıyaslama Gezgini)
├── packaging/                  # Homebrew, Scoop ve Winget manifestleri
├── desktop/
│   ├── macos/                  # macOS WKWebView uygulaması ve DMG betikleri
│   └── windows/                # Windows x64 masaüstü uygulaması ve ZIP betikleri
├── examples/                   # Tek dosya, STL, v1.3 ve v1.4 özellikleri, stres testi (v1–v3) ve çoklu dosya projeleri
├── tests/                      # Entegrasyon ve uçtan uca doğrulama testleri
└── scripts/                    # Python E2E doğrulama betiği
```

---

## Lisans

OxideBridge, [MIT Lisansı](LICENSE) altında dağıtılmaktadır.

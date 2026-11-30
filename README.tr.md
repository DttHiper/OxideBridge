# OxideBridge

[English](README.md) | **Türkçe**

**OxideBridge**, harici bağımlılığı olmayan (yalnızca Rust `std` tabanlı), hızlı ve çift yönlü (**C++20 ↔ Rust**) bir kaynak kod dönüştürücü (transpiler) ve masaüstü stüdyo uygulamasıdır.

Tek dosya **C++ ↔ Rust** çevirisinin yanı sıra **çift yönlü çoklu dosya proje dönüşümünü** destekler: çoklu dosya (`.h`, `.hpp`, `.cpp`) C++ projelerini döngüsel başlık bağımlılıklarıyla birlikte çözümleyip derlenebilir bir **Rust Cargo projesine** (`Cargo.toml`, `src/main.rs`, `src/common.rs`, `src/<modül>.rs`) dönüştürür; çoklu dosya **Rust Cargo projelerini** ise modüler bir **CMake C++17/20/23 projesine** (`CMakeLists.txt`, `include/oxide_common.h`, `include/oxide_mods/<modül>.h`, `src/<modül>.cpp`) çevirir.

---

## Özellikler

- **Sıfır Harici Bağımlılık**: Dönüştürücü motoru, gömülü HTTP/JSON sunucusu ve ZIP arşivleyici yalnızca Rust `std` ile yazılmıştır.
- **Çift Yönlü Dönüşüm (C++ ↔ Rust)**:
  - **C++20 → Rust**: Sınıflar, kalıtım, `virtual`/`override`, CRTP şablonları, operatör aşırı yükleme, akıllı işaretçiler (`unique_ptr`, `shared_ptr`), lambdalar, STL konteyner/algoritmaları (`vector`, `map`, `set`, `unordered_set`, `deque`, `stack`, `priority_queue`, `optional`, `variant`, `tuple`, `ostringstream`), korutinler (`co_yield`), C variadic argümanlar ve otomatik `mut` çıkarımı.
  - **Rust → C++17 / C++20 / C++23**: `Result<T, E>` ve `?` hata yayılımı, özyinelemeli `Box<T>` yapıları, jenerik `struct`/`impl`/`fn` şablonları, `closure` ve `fn(...)` işaretçileri, `BTreeSet` / `HashSet` / `VecDeque` / `BinaryHeap` / `BTreeMap`, `struct` enum varyantları, `match` guard'ları, aralık desenleri, sarmalayan (wrapping) bit işlemleri ve `type` takma adları (seçilebilir hedef C++ standardı ile).
- **Çift Yönlü Çoklu Dosya Projeleri**:
  - **C++ → Rust Crate**: Yerel `#include "..."` grafiği, `#ifndef` / `#pragma once` guard, forward declaration ve döngüsel bağımlılık (`entity.h` ↔ `scene.h`) desteği. Her `.cpp` dosyasını ayrı bir Rust modülüne ayırır, `static` fonksiyonları izole eder ve `extern` global / `inline` yardımcıları `src/common.rs` içinde toplar.
  - **Rust → CMake C++ Projesi**: Çoklu dosya Rust projelerini (`Cargo.toml`, `src/*.rs`) ve `mod` / `use` bağımlılıklarını çözümleyerek `CMakeLists.txt`, `include/oxide_common.h`, `include/oxide_mods/<modül>.h` ve `src/<modül>.cpp` dosyalarını üretir.
  - Her iki yön de klasör seçimi, sürükle-bırak ve tek tıkla **ZIP** dışa aktarmayı destekler.
- **Otomatik Eşdeğerlik Doğrulama ve Kıyaslama (`--verify`)**: Kaynak ve hedef kodu `clang++`/`g++` ve `rustc` ile derleyip `stdout` çıktılarını karşılaştırır; ayrıca derleme süresi, çalışma süresi (`µs`) ve ikili dosya boyutunu kıyaslar.
- **Kod Kalite Puanlama ve Biçimlendirme**:
  - **Güvenlik ve Modernlik Analizörü**: Üretilen kod için `A+`–`D` kalite puanı hesaplar; Rust çıktılarında `unsafe` blokları, ham işaretçileri ve `.clone()` çağrılarını (isteğe bağlı **Strict Safe Rust** moduyla), C++ çıktılarında ise modern yapıları ve ham bellek kullanımını denetler.
  - **Kod Biçimlendirme**: Sistemde mevcutsa `rustfmt` ve `clang-format` ile tek tıkla veya otomatik biçimlendirme yapar.
- **İzleme Modu (`watch`)**: Belirtilen dosya veya klasördeki değişiklikleri izleyip kayıt anında otomatik olarak yeniden dönüştürür ve isteğe bağlı doğrular.
- **macOS & Windows Masaüstü Uygulaması (EN / TR)**:
  - macOS için yerel `OxideBridge.app` / `OxideBridge.dmg`, Windows (x64) için taşınabilir `OxideBridge.exe` / `OxideBridge-Windows-x64.zip` paketleri.
  - **Canlı Mod (Live Mode)** destekli çift panelli editör, Tek/Çoklu Dosya modu, sürükle-bırak, **IR İnceleyici**, **Toplu Çeviri**, telemetri çubuğu (parse/passes/codegen süreleri ve IR öğe sayısı), **Ayarlar çekmecesi**, Koyu/Açık tema, **İngilizce / Türkçe** arayüz dil seçimi (varsayılan İngilizce) ve GitHub Releases üzerinden **Dahili Güncelleme Denetleyicisi / Uygulama İçi Güncelleyici**.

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
- **Python 3** *(isteğe bağlı — E2E betiği için)*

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
make app          # macOS: OxideBridge.app
make dmg          # macOS: OxideBridge.dmg
make win          # Windows x64: OxideBridge-Windows-x64.zip (mingw-w64 + x86_64-pc-windows-gnu)
make release-all  # Her iki platform paketini oluşturur
```

Windows üzerinde doğrudan paketlemek için (PowerShell):

```powershell
.\desktop\windows\build_win.ps1
```

### Komut Satırı (CLI)

```bash
# C++ -> Rust (zamanlama istatistikleriyle)
./target/release/oxide-bridge transpile examples/cpp_to_rust/01_basics_and_math.cpp -o out.rs --stats

# Rust -> C++20 ve otomatik derleme / stdout doğrulama
./target/release/oxide-bridge transpile examples/rust_to_cpp/01_basics_and_math.rs -o out.cpp --verify

# Doğrudan eşdeğerlik doğrulama
./target/release/oxide-bridge verify examples/rust_to_cpp/01_basics_and_math.rs

# Toplu klasör çevirisi (--cpp-std c++17|c++20|c++23 destekli)
./target/release/oxide-bridge batch examples/rust_to_cpp generated/cpp --to cpp --cpp-std c++20 --verify
./target/release/oxide-bridge batch examples/cpp_to_rust generated/rust --to rust --verify

# Dosya veya klasör değişikliklerini izleyip otomatik dönüştürme
./target/release/oxide-bridge watch examples/cpp_to_rust/01_basics_and_math.cpp out.rs --to rust --verify

# Ara Temsil (IR) çıktısı
./target/release/oxide-bridge dump-ir examples/cpp_to_rust/01_basics_and_math.cpp
```

---

## Proje Yapısı

```text
OxideBridge/
├── Cargo.toml                  # Paket ve ikili dosya tanımları
├── build.rs                    # Windows simge ve sürüm kaynağı gömme
├── Makefile                    # Derleme, test ve paketleme hedefleri
├── .github/workflows/          # Otomatik macOS & Windows GitHub Release
├── src/                        # Dönüştürücü motoru, IR, geçişler, analizör, biçimlendirici, güncelleyici, sunucu ve doğrulayıcı
├── ui/                         # Gömülü web arayüzü (EN / TR)
├── desktop/
│   ├── macos/                  # macOS WKWebView uygulaması ve DMG betikleri
│   └── windows/                # Windows x64 masaüstü uygulaması ve ZIP betikleri
├── examples/                   # Tek dosya, STL, uç durum, stres testi (v1–v3) ve çoklu dosya C++/Rust projeleri
├── tests/                      # Entegrasyon ve uçtan uca doğrulama testleri
└── scripts/                    # Python E2E doğrulama betiği
```

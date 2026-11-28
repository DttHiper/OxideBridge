# OxideBridge (`oxide-bridge`)

**OxideBridge**, harici bağımlılığı olmayan (yalnızca Rust `std` tabanlı), hızlı ve çift yönlü (**C++ ↔ Rust**) bir kaynak kod dönüştürücü (transpiler) ve masaüstü stüdyo uygulamasıdır.

Tek dosya **C++ ↔ Rust** çevirisinin yanı sıra çoklu dosya (`.h`, `.hpp`, `.cpp`) ve klasör yapısındaki C++ projelerini çözümleyerek derlenebilir, modüler bir **Rust Cargo projesine** (`Cargo.toml`, `src/main.rs`, `src/common.rs`, `src/<modül>.rs`) dönüştürür.

---

## Öne Çıkan Özellikler

- **Sıfır Harici Bağımlılık**: Hem çekirdek dönüştürücü hem yerel HTTP sunucusu hem de ZIP paketleyici yalnızca Rust standart kütüphanesi (`std`) ile yazılmıştır.
- **Çift Yönlü Tek Dosya Dönüşümü (C++20 ↔ Rust)**:
  - Sınıflar, kalıtım, sanal metotlar (`virtual`/`override`), CRTP şablonları, operatör aşırı yükleme, akıllı işaretçiler (`unique_ptr`, `shared_ptr`), lambdalar, STL konteyner/algoritmaları (`vector`, `map`, `set`, `unordered_set`, `deque`, `stack`, `priority_queue`, `optional`, `variant`, `tuple`, `ostringstream`), korutinler (`co_yield`), C variadic argümanlar ve otomatik `mut` çıkarımı.
- **Çoklu Dosya ve Klasör Desteği (C++ → Rust Crate)**:
  - Yerel `#include "..."` grafiği çözümleme, `#ifndef` / `#pragma once` header guard ve `class X;` forward declaration tanıma.
  - Döngüsel bağımlılıkları (ör. `entity.h` ↔ `scene.h`) hata vermeden geçerli Rust modüllerine dönüştürme.
  - Her `.cpp` dosyasını ayrı bir Rust modülüne (`src/entity.rs`, `src/scene.rs` vb.) ayırma; farklı `.cpp` dosyalarındaki aynı isimli `static` fonksiyonları kendi modüllerinde gizli (`fn`) tutma.
  - `extern` global değişkenleri ve header içindeki `inline` yardımcı fonksiyonları ortak `src/common.rs` modülünde toplama.
  - Üretilen Rust projesini sekmeli modül görünümünde inceleme ve tek tıkla **ZIP** olarak indirme.
- **Otomatik Derleme ve Çıktı Doğrulama**: `clang++ -std=c++20` ve `rustc` ile kaynak ve hedef kodu otomatik derleyip `stdout` çıktılarını birebir karşılaştırır.
- **Web Arayüzü ve Yerel macOS Uygulaması (`OxideBridge.app`)**:
  - Canlı sözdizimi vurgulamalı çift panelli editör, Tek Dosya / Çoklu Dosya mod geçişi, dosya/klasör sürükle-bırak, IR İnceleyici, Toplu Çeviri ve Koyu/Açık tema.

---

## Mimari

```text
  C++ Kaynak (.h/.hpp/.cpp) ──▶ [Preprocessor, Lexer & Parser] ──┐
                                                                  ├──▶ [Ortak IR + Analiz Geçişleri] ──┬──▶ [Rust Üretici] ──▶ .rs / Crate
  Rust Kaynak (.rs)         ──▶ [Rust Lexer & Parser]          ──┘                                     └──▶ [C++20 Üretici] ──▶ .cpp
```

---

## Proje Yapısı

```text
oxide-bridge/
├── Cargo.toml                  # Rust paket ve kütüphane yapılandırması
├── Makefile                    # Derleme, test, UI ve macOS paketleme hedefleri
├── README.md                   # Proje dokümantasyonu
├── src/
│   ├── main.rs                 # CLI arayüzü (transpile, verify, batch, dump-ir, ui)
│   ├── lib.rs                  # Kütüphane giriş noktası ve zamanlama istatistikleri
│   ├── project.rs              # Çoklu dosya C++ analiz ve modüler Rust crate üreticisi
│   ├── zip.rs                  # Harici bağımlılıksız PKZIP arşivleyici
│   ├── server.rs               # Gömülü HTTP/JSON API ve arayüz sunucusu
│   ├── verifier.rs             # clang++ / rustc ile otomatik eşdeğerlik doğrulayıcı
│   ├── diagnostics.rs          # Hata raporlama, Span ve dil tanımları
│   ├── json.rs                 # Minimal JSON ayrıştırıcı/serileştirici
│   ├── ir/                     # Dil-bağımsız Ara Temsil (IR) ve formatlayıcı
│   ├── frontend/
│   │   ├── cpp/                # C++ önişlemci, lexer ve parser
│   │   └── rust/               # Rust lexer ve parser
│   ├── passes/                 # Sembol tablosu, C++ indirgeme, normalizasyon, mut çıkarımı
│   └── backend/                # Rust ve C++20 kod üreticileri
├── ui/                         # Tek/çoklu dosya destekli web arayüzü (HTML/CSS/JS)
├── desktop/macos/              # Yerel macOS WKWebView uygulaması (OxideBridge.app)
├── examples/                   # Tek dosya, stres, STL ve çoklu dosya örnek projeler
├── tests/                      # Entegrasyon ve uçtan uca doğrulama testleri
└── scripts/                    # Python E2E doğrulama betiği
```

---

## Gereksinimler

- **Rust Toolchain** (`rustc` ve `cargo`, Rust 1.80+ önerilir; `std::sync::LazyLock` desteği için)
- **C++20 Derleyici** (`clang++` — `--verify` ve doğrulama testleri için)
- **Python 3** *(isteğe bağlı — `scripts/run_e2e_suite.py` betiği için)*
- **macOS Xcode Command Line Tools** *(isteğe bağlı — yalnızca `OxideBridge.app` paketlemek için)*

---

## İndirme ve Kurulum (macOS DMG)

Kaynak koddan derlemek istemiyorsanız hazır macOS kurulum dosyasını (`.dmg`) doğrudan indirip kullanabilirsiniz:

1. GitHub deposunun sağ tarafındaki **Releases** sayfasına gidin ve en güncel sürümden **`OxideBridge.dmg`** dosyasını indirin.
2. İndirilen **`OxideBridge.dmg`** dosyasına çift tıklayarak disk görüntüsünü açın.
3. Açılan pencerede **`OxideBridge.app`** simgesini **`Applications` (Uygulamalar)** klasörüne sürükleyip bırakın.
4. **İlk Açılış (macOS Gatekeeper Uyarısı)**:
   - Uygulama Apple Developer hesabı olmadan yerel (ad-hoc) imzalandığı için ilk açılışta macOS *"Geliştirici doğrulanamıyor"* uyarısı gösterebilir.
   - Açmak için **`Applications`** klasöründe `OxideBridge.app` üzerine **sağ tıklayıp → Aç (Open)** seçeneğini seçin ve onaylayın.
   - Alternatif olarak Terminal üzerinden karantina özniteliğini kaldırıp doğrudan açabilirsiniz:
     ```bash
     xattr -cr /Applications/OxideBridge.app
     open /Applications/OxideBridge.app
     ```
   - İlk onaydan sonra uygulama her seferinde normal çift tıklama ile doğrudan açılır.

---

## Kaynak Koddan Kurulum

### 1. Depoyu Klonlayın
```bash
git clone https://github.com/<kullanici-adiniz>/oxide-bridge.git
cd oxide-bridge
```

### 2. Projeyi Derleyin
```bash
cargo build --release
```
Derleme tamamlandığında çalıştırılabilir dosya `target/release/oxide-bridge` konumunda oluşur.

### 3. Kurulumu Doğrulayın (Testler)
```bash
cargo test
python3 scripts/run_e2e_suite.py
```

---

## Kullanım

### Yerel Web Arayüzü
```bash
# Yerel sunucuyu başlatır ve varsayılan tarayıcıyı açar (http://127.0.0.1:8787)
./target/release/oxide-bridge ui --open
# veya
make ui
```

### Bağımsız macOS Masaüstü Uygulaması (`OxideBridge.app` ve `OxideBridge.dmg`)
```bash
# Yerel macOS uygulamasını derler ve imzalar
make app

# Uygulamayı açar
open OxideBridge.app

# Dağıtım için sıkıştırılmış macOS kurulum dosyası (OxideBridge.dmg) oluşturur
make dmg
```

### Komut Satırı (CLI)

**Tek dosya çevirisi:**
```bash
# C++ -> Rust
./target/release/oxide-bridge transpile examples/cpp_to_rust/01_basics_and_math.cpp -o out.rs

# Rust -> C++20 ve otomatik derleme/çıktı doğrulama
./target/release/oxide-bridge transpile examples/rust_to_cpp/01_basics_and_math.rs -o out.cpp --verify
```

**Toplu klasör çevirisi ve doğrulama:**
```bash
./target/release/oxide-bridge batch examples/rust_to_cpp generated/cpp --to cpp --verify
./target/release/oxide-bridge batch examples/cpp_to_rust generated/rust --to rust --verify
```

**Ara Temsil (IR) inceleme:**
```bash
./target/release/oxide-bridge dump-ir examples/cpp_to_rust/01_basics_and_math.cpp
```

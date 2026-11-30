use crate::diagnostics::Language;
use crate::ir::Program;
use crate::sourcemap::ExplanationEntry;

/// Builds human-readable bilingual ("Why was it translated this way?") explanations
/// anchored to 1-based line ranges in the generated target code.
pub fn build_explanations(
    _program: &Program,
    _src_code: &str,
    dst_code: &str,
    from: Language,
    to: Language,
) -> Vec<ExplanationEntry> {
    let mut entries: Vec<ExplanationEntry> = Vec::new();
    let lines: Vec<&str> = dst_code.lines().collect();

    for (idx, raw) in lines.iter().enumerate() {
        let lno = idx + 1;
        let t = raw.trim();
        if t.is_empty() || t.starts_with("//") {
            continue;
        }

        match (from, to) {
            (Language::Cpp, Language::Rust) => {
                if t.starts_with("enum OxideError") {
                    entries.push(ExplanationEntry {
                        target_line_start: lno,
                        target_line_end: lno,
                        category: "exception".to_string(),
                        title_en: "Generated OxideError Enum".to_string(),
                        title_tr: "Otomatik OxideError Enum'u".to_string(),
                        reason_en: "C++ `throw` expressions were mapped to a typed `OxideError` enum so errors propagate safely via `Result<T, OxideError>` instead of panicking.".to_string(),
                        reason_tr: "C++ `throw` ifadeleri, panik yerine `Result<T, OxideError>` ile güvenli hata yayılımı için tipli bir `OxideError` enum'una dönüştürüldü.".to_string(),
                    });
                } else if t.contains("-> Result<") && t.contains("OxideError>") {
                    entries.push(ExplanationEntry {
                        target_line_start: lno,
                        target_line_end: lno,
                        category: "exception".to_string(),
                        title_en: "Throwing Function → Result<T, OxideError>".to_string(),
                        title_tr: "Hata Fırlatan Fonksiyon → Result<T, OxideError>".to_string(),
                        reason_en: "This function can throw or propagate a C++ exception, so its return type was upgraded to `Result<T, OxideError>` with `?` propagation.".to_string(),
                        reason_tr: "Bu fonksiyon C++ istisnası fırlatabildiği veya iletebildiği için dönüş tipi `?` yayılımıyla `Result<T, OxideError>` yapıldı.".to_string(),
                    });
                } else if t.starts_with("match (|| -> Result<") {
                    entries.push(ExplanationEntry {
                        target_line_start: lno,
                        target_line_end: lno,
                        category: "exception".to_string(),
                        title_en: "try / catch → Result match".to_string(),
                        title_tr: "try / catch → Result match".to_string(),
                        reason_en: "The C++ `try { ... } catch (...)` block was lowered into a closure returning `Result` matched against `Ok` / `Err(OxideError::...)` arms.".to_string(),
                        reason_tr: "C++ `try { ... } catch (...)` bloğu, `Ok` / `Err(OxideError::...)` kollarıyla eşlenen `Result` döndüren bir `match` akışına çevrildi.".to_string(),
                    });
                } else if t.contains("Cow<") && t.contains("str>") {
                    entries.push(ExplanationEntry {
                        target_line_start: lno,
                        target_line_end: lno,
                        category: "zero_copy".to_string(),
                        title_en: "Zero-Copy Cow<'a, str> Return".to_string(),
                        title_tr: "Kopyalamasız Cow<'a, str> Dönüşü".to_string(),
                        reason_en: "The function returns either a borrowed input slice or a newly constructed string, so `Cow<'a, str>` avoids allocation on the borrowed path.".to_string(),
                        reason_tr: "Fonksiyon bazen ödünç alınan girdiyi bazen yeni bir `String` döndürdüğü için, ödünç yolunda bellek ayırmayı önlemek üzere `Cow<'a, str>` seçildi.".to_string(),
                    });
                } else if (t.starts_with("fn ") || t.starts_with("pub fn "))
                    && (t.contains(": &str") || t.contains(": &'a str") || t.contains(": &[") || t.contains(": &'a ["))
                {
                    let has_lt = t.contains("<'a");
                    entries.push(ExplanationEntry {
                        target_line_start: lno,
                        target_line_end: lno,
                        category: "zero_copy".to_string(),
                        title_en: if has_lt {
                            "Zero-Copy Borrow & 'a Lifetime"
                        } else {
                            "Zero-Copy Slice Borrow (&str / &[T])"
                        }
                        .to_string(),
                        title_tr: if has_lt {
                            "Kopyalamasız Ödünç Alma ve 'a Ömrü"
                        } else {
                            "Kopyalamasız Dilim Ödünç Alma (&str / &[T])"
                        }
                        .to_string(),
                        reason_en: "Read-only `const std::string&` / `std::string_view` / `const std::vector<T>&` / `std::span` was detected without mutation or move, so `&str` / `&[T]` was chosen to avoid cloning.".to_string(),
                        reason_tr: "Salt okunur `const std::string&` / `std::string_view` / `const std::vector<T>&` / `std::span` tespit edildiği ve mutasyon/taşıma gerekmediği için kopyalamasız `&str` / `&[T]` seçildi.".to_string(),
                    });
                } else if t.contains("Arc::new(std::sync::Mutex::new") || t.contains("std::sync::Arc<std::sync::Mutex") {
                    entries.push(ExplanationEntry {
                        target_line_start: lno,
                        target_line_end: lno,
                        category: "concurrency".to_string(),
                        title_en: "Thread-Safe Arc<Mutex<T>>".to_string(),
                        title_tr: "İş Parçacığı Güvenli Arc<Mutex<T>>".to_string(),
                        reason_en: "Shared state across `std::thread` with `std::mutex` was wrapped in `Arc<Mutex<T>>` to satisfy Rust's `Send + Sync` thread-safety rules.".to_string(),
                        reason_tr: "Çoklu iş parçacığı (`std::thread` + `std::mutex`) paylaşımı nedeniyle Rust'ın `Send + Sync` kurallarına uygun `Arc<Mutex<T>>` üretildi.".to_string(),
                    });
                } else if t.starts_with("impl Drop for ") {
                    entries.push(ExplanationEntry {
                        target_line_start: lno,
                        target_line_end: lno,
                        category: "raii".to_string(),
                        title_en: "C++ Destructor → Drop Trait".to_string(),
                        title_tr: "C++ Yıkıcı → Drop Trait".to_string(),
                        reason_en: "The C++ `~Destructor` was mapped to `impl Drop` for deterministic RAII cleanup when values leave scope.".to_string(),
                        reason_tr: "Kapsam dışına çıkıldığında deterministik RAII temizliği için C++ yıkıcı metodu `impl Drop` olarak eşlendi.".to_string(),
                    });
                } else if t.starts_with("trait ") && t.contains("VTable") {
                    entries.push(ExplanationEntry {
                        target_line_start: lno,
                        target_line_end: lno,
                        category: "polymorphism".to_string(),
                        title_en: "Virtual Dispatch → VTable Trait".to_string(),
                        title_tr: "Sanal Metotlar → VTable Trait".to_string(),
                        reason_en: "C++ `virtual` / `override` polymorphism was lowered to a Rust trait object (`&dyn *VTable`) with `Any` downcasting.".to_string(),
                        reason_tr: "C++ `virtual` / `override` çok biçimliliği `Any` destekli bir Rust trait nesnesine (`&dyn *VTable`) dönüştürüldü.".to_string(),
                    });
                } else if t.starts_with("let mut ") && entries.len() < 24 {
                    entries.push(ExplanationEntry {
                        target_line_start: lno,
                        target_line_end: lno,
                        category: "mutability".to_string(),
                        title_en: "Inferred Mutability (`let mut`)".to_string(),
                        title_tr: "Çıkarılan Değiştirilebilirlik (`let mut`)".to_string(),
                        reason_en: "This binding is reassigned or mutated later in the function body, so the mutability pass marked it `let mut` (keeping all other bindings immutable `let`).".to_string(),
                        reason_tr: "Bu değişken fonksiyon gövdesinde sonradan değiştirildiği için mutability geçişi tarafından `let mut` olarak işaretlendi (diğerleri salt okunur `let` kaldı).".to_string(),
                    });
                }
            }
            (Language::Rust, Language::Cpp) => {
                if t.contains("OxideResult<") {
                    entries.push(ExplanationEntry {
                        target_line_start: lno,
                        target_line_end: lno,
                        category: "exception".to_string(),
                        title_en: "Result<T, E> → OxideResult<T, E>".to_string(),
                        title_tr: "Result<T, E> → OxideResult<T, E>".to_string(),
                        reason_en: "Rust `Result<T, E>` and `?` propagation were mapped to a zero-dependency `OxideResult<T, E>` (`std::variant`) wrapper.".to_string(),
                        reason_tr: "Rust `Result<T, E>` ve `?` yayılımı, bağımlılıksız `OxideResult<T, E>` (`std::variant`) sarmalayıcısına eşlendi.".to_string(),
                    });
                } else if t.starts_with("try {") || t.contains("throw std::runtime_error") {
                    entries.push(ExplanationEntry {
                        target_line_start: lno,
                        target_line_end: lno,
                        category: "exception".to_string(),
                        title_en: "Result / ? → C++ Exceptions".to_string(),
                        title_tr: "Result / ? → C++ İstisnaları".to_string(),
                        reason_en: "With C++ exceptions mode enabled, `Err(...)` throws `std::runtime_error` and `match`/`if let` on `Result` lowers to `try / catch`.".to_string(),
                        reason_tr: "C++ istisna modu etkinken `Err(...)` ifadesi `std::runtime_error` fırlatır ve `Result` eşleşmesi `try / catch` bloğuna dönüştürülür.".to_string(),
                    });
                } else if t.contains("OxideMutex<") || t.contains("std::atomic<") {
                    entries.push(ExplanationEntry {
                        target_line_start: lno,
                        target_line_end: lno,
                        category: "concurrency".to_string(),
                        title_en: "Rust Sync → C++ Mutex / Atomic".to_string(),
                        title_tr: "Rust Eşzamanlılık → C++ Mutex / Atomic".to_string(),
                        reason_en: "Rust `Mutex<T>` / `Atomic*` primitives were mapped to `OxideMutex<T>` and `std::atomic<T>` for thread-safe C++20 execution.".to_string(),
                        reason_tr: "Rust `Mutex<T>` / `Atomic*` yapıları güvenli C++20 eşzamanlılığı için `OxideMutex<T>` ve `std::atomic<T>` olarak eşlendi.".to_string(),
                    });
                } else if t.contains("std::unique_ptr<") || t.contains("oxide_box") {
                    entries.push(ExplanationEntry {
                        target_line_start: lno,
                        target_line_end: lno,
                        category: "raii".to_string(),
                        title_en: "Box<T> → Owned C++ Pointer".to_string(),
                        title_tr: "Box<T> → Sahipli C++ İşaretçisi".to_string(),
                        reason_en: "Rust `Box<T>` heap ownership was translated to RAII smart pointer semantics (`std::unique_ptr` / `oxide_box`).".to_string(),
                        reason_tr: "Rust `Box<T>` yığın sahipliği deterministik RAII akıllı işaretçi semantiğine (`std::unique_ptr` / `oxide_box`) çevrildi.".to_string(),
                    });
                }
            }
            _ => {}
        }
    }

    entries
}

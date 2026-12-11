(() => {
  "use strict";

  const I18N = {
    en: {
      brand_sub: "C++ ↔ Rust Studio",
      aria_views: "Views",
      aria_ui_lang: "UI Language",
      aria_mode: "Mode",
      aria_example: "Select Example",
      aria_proj_example: "Select Project Example",
      aria_output_tabs: "Generated Module Files",
      nav_group_studio: "Studio",
      nav_group_analysis: "Analysis",
      sidebar_toggle_title: "Toggle sidebar (⌘B)",
      nav_transpiler: "Transpiler",
      nav_ir: "IR Inspector",
      nav_graph: "Dependency Graph",
      nav_diff: "Diff",
      nav_audit: "Audit",
      nav_benchmark: "Benchmark",
      nav_batch: "Batch",
      live_title: "Transpile live while typing (120ms debounce)",
      live_label: "Live",
      theme_title: "Toggle Theme (Dark / Light)",
      theme_aria: "Toggle Theme",
      mode_single: "Single File",
      mode_project: "Multi-File",
      swap_title: "Swap Languages",
      example_placeholder: "Load example",
      open_file: "Open File",
      proj_example_placeholder: "Project example",
      select_files: "Select Files",
      select_folder: "Select Folder",
      new_file: "+ New File",
      btn_transpile: "Transpile",
      btn_verify: "Compile & Verify",
      verify_title: "Compile & Compare Outputs (Ctrl/Cmd + Shift + Enter)",
      drop_hint: "Drop .cpp / .h / .rs files or a project folder here",
      btn_clear: "Clear",
      project_files: "Project Files",
      editor_placeholder: "Write or drag & drop your C++ or Rust code here",
      btn_copy: "Copy",
      btn_copied: "Copied",
      btn_download: "Download",
      btn_download_zip: "Download ZIP",
      btn_close: "Close",
      orig_stdout_label: "Original Output (stdout)",
      target_stdout_label: "Transpiled Output (stdout)",
      stat_parse: "Parse",
      stat_pass: "Passes",
      stat_codegen: "Codegen",
      stat_total: "Total",
      stat_items: "IR Items",
      status_ready: "Ready",
      status_ok: "Transpiled successfully",
      status_err: "Transpile error",
      status_conn_err: "Server connection error",
      status_proj_ok: "Project transpiled successfully",
      status_proj_err: "Project transpile error",
      ir_title: "Intermediate Representation (IR) Tree",
      btn_refresh: "Refresh",
      btn_copy_ir: "Copy IR",
      ir_empty: "Enter code in the Transpiler tab to inspect IR",
      ir_err: "Error",
      ir_conn_err: "Connection error",
      batch_presets: "Presets",
      batch_in_label: "Input Directory",
      batch_out_label: "Output Directory",
      batch_pick_in_title: "Select Input Directory",
      batch_pick_out_title: "Select Output Directory",
      batch_pick_hint: "Click to choose folder",
      batch_pick_err: "Failed to open folder picker",
      batch_to_auto: "Auto",
      batch_proj_mode: "Multi-File Project",
      proj_dir_err: "Failed to load project folder",
      batch_to_label: "Target Language",
      btn_run_batch: "Run Batch",
      btn_running: "Running...",
      kpi_total: "Total Files",
      kpi_passed: "Passed",
      kpi_avg: "Avg. Transpile",
      th_file: "File",
      th_output: "Output",
      th_status: "Status",
      th_time: "Transpile Time",
      th_compile: "Compile (Original / Target)",
      batch_empty: "Click the button above to run a batch transpilation.",
      meta_lines_chars: "{lines} lines · {chars} chars",
      src_pane: "Source Code ({lang})",
      dst_pane: "Transpiled Code ({lang})",
      src_file_pane: "Source: {path}",
      dst_file_pane: "Output: {path}",
      ir_source: "Source: {lang}",
      cpp_examples_group: "C++ → Rust Examples",
      rs_examples_group: "Rust → C++20 Examples",
      multi_file_tag: "Multi-File",
      verify_enter_code: "Enter code first before verifying.",
      verify_compiling: "Compiling",
      verify_proj_compiling: "Compiling project",
      verify_err_pill: "Error",
      verify_pass_pill: "Verified",
      verify_fail_pill: "Verification failed",
      verify_conn_pill: "Connection error",
      verify_unknown_err: "Unknown error",
      verify_mismatch: "Output mismatch",
      verify_empty_out: "(empty output)",
      verify_times_single: "Original: {orig}ms · Target: {target}ms",
      verify_times_proj: "C++20: {orig}ms · Rust Crate: {target}ms",
      verify_pass_toast: "Compilation and output verification passed",
      verify_proj_pass_toast: "Multi-file compilation and output verification passed",
      verify_proj_enter: "Load project files first before verifying.",
      ex_load_fail: "Failed to load example",
      ex_load_err: "Error loading example",
      proj_load_fail: "Failed to load project example",
      proj_load_err: "Error loading project example",
      file_loaded: "{name} loaded",
      files_loaded: "{count} files loaded",
      no_cpp_files: "No supported .h/.hpp/.cpp files found",
      copied_code: "Transpiled code copied to clipboard",
      copied_ir: "IR output copied to clipboard",
      batch_err: "Batch transpile error",
      batch_done: "Batch complete: {passed}/{total} passed",
      batch_conn_err: "Connection error during batch run",
      pill_verified: "Verified",
      pill_transpiled: "Transpiled",
      pill_error: "Error",
      remove_file: "Remove File",
      chip_modules: "Modules",
      chip_guards: "Header Guards",
      chip_fdecl: "Forward Decl",
      chip_cycles: "Circular Deps",
      cycles_resolved: "{count} resolved",
      items_files: "{count} files",
      prompt_new_file: "New file name (.h, .hpp, .cpp, or .rs)",
      new_file_modal_title: "Create Project File",
      new_file_create_btn: "Create File",
      zip_transpile_first: "Transpile the project before downloading",
      zip_create_fail: "Could not create ZIP",
      zip_dl_fail: "Failed to download ZIP",
      zip_dl_ok: "Rust project downloaded as ZIP",
      zip_dl_err: "Error downloading ZIP",
      settings_title: "Settings & Updates",
      settings_heading: "Transpiler Settings",
      setting_cpp_std: "Target C++ Standard",
      setting_naming_style: "Naming Style",
      naming_preserve: "Preserve",
      naming_idiomatic: "Idiomatic (snake / camel)",
      verify_fuzz_bounds: "Fuzz Bounds",
      verify_fuzz_title: "Test boundary values (0, -1, 1, INT_MAX, INT_MIN, empty)",
      verify_sanitizers: "Sanitizers",
      verify_sanitizers_title: "Run C++ ASan/UBSan & Rust Miri (if installed)",
      verify_inputs_placeholder: "stdin cases (e.g. 5 | 42)",
      quick_fixes_heading: "Quick-Fix Suggestions",
      apply_fix_btn: "Apply Fix",
      fix_applied_toast: "Quick-fix applied",
      graph_title: "Interactive Dependency Graph",
      graph_legend_dep: "Include / Mod",
      graph_legend_cycle: "Resolved Cycle",
      graph_reset: "Reset",
      graph_empty_hint: "Load a Multi-File project to visualize #include / mod dependencies and resolved circular dependencies.",
      graph_load_sample: "Load Sample Project",
      graph_kind: "Kind",
      graph_cycle: "Cycle",
      graph_cycle_yes: "Yes (Resolved)",
      graph_cycle_no: "No",
      graph_depends_on: "Depends on",
      graph_used_by: "Used by",
      graph_none: "None",
      graph_nodes_edges: "{nodes} nodes · {edges} edges",
      close_label: "Close",
      diff_preset_cppstd: "C++17 vs C++23",
      diff_preset_strict: "Strict Safe: Off vs On",
      diff_preset_naming: "Naming: Preserve vs Idiomatic",
      diff_preset_exc: "C++ Exceptions: Off vs On",
      btn_compare: "Compare",
      diff_config_a: "Configuration A (Left)",
      diff_config_b: "Configuration B (Right)",
      diff_strict_short: "Strict Safe",
      diff_exc_short: "C++ Exceptions",
      diff_empty: "Enter code in Transpiler and click Compare to inspect differences across settings.",
      diff_only_changes: "Changes Only",
      diff_unchanged_hunk: "unchanged lines — click to expand",
      diff_identical_note: "Output code is identical for both configurations (+0 / -0). Note: Strict Safe applies to C++ → Rust, C++17/20/23 & C++ Exceptions apply to Rust → C++, and Naming converts non-idiomatic identifiers.",
      setting_auto_format: "Auto-format output (rustfmt / clang-format)",
      setting_strict_safe: "Strict Safe Rust scoring",
      setting_preserve_comments: "Emit generated file header comment",
      btn_check_update: "Check for Updates",
      btn_format: "Format",
      fmt_ok: "Formatted with {tool}",
      fmt_unavailable: "Formatter unavailable ({msg})",
      update_checking: "Checking GitHub Releases...",
      update_latest: "You are on the latest version (v{version}).",
      update_avail: "New version available: {latest} (current v{current})",
      update_err: "Could not check updates: {err}",
      update_open_btn: "Open Release Page",
      update_offline: "Offline — update check skipped.",
      update_modal_title: "New Update Available",
      update_notes_heading: "What's New in {version}",
      update_notes_empty: "Bug fixes, performance improvements, and stability updates.",
      update_view_github: "View on GitHub",
      update_btn_skip: "Skip This Version",
      update_btn_later: "Remind Me Later",
      update_btn_install: "Install Update",
      update_btn_install_now: "Install & Restart",
      update_btn_retry: "Retry Install",
      update_btn_open_release: "Download from GitHub",
      update_stage_starting: "Preparing update...",
      update_stage_downloading: "Downloading update package...",
      update_stage_extracting: "Extracting update package...",
      update_stage_installing: "Installing update...",
      update_stage_restarting: "Update installed. Restarting OxideBridge",
      update_stage_opened_installer: "Installer opened. Follow the window to finish updating.",
      update_install_err: "Update failed: {err}",
      update_skipped_toast: "Skipped {version}. You will be notified on the next release.",
      bench_compile: "Compile Time",
      bench_runtime: "Execution Time",
      bench_size: "Binary Size",
      quality_safety: "Safe",
      quality_modernity: "Modern",
      proj_cpp_group: "C++ → Rust Crate",
      proj_rs_group: "Rust Crate → C++",
      rust_crate_badge: "Rust Crate",
      cpp_proj_badge: "C++ Project",
      setting_cpp_exceptions: "Rust Result → C++ try/catch exceptions",
      verify_auto_heal: "Auto-Heal",
      verify_auto_heal_title: "Automatically repair common compiler errors (up to 3 attempts)",
      heal_applied_heading: "Auto-Heal Applied ({count} fix(es) in {attempts} attempt(s)):",
      audit_title: "Migration Readiness & Risk Audit",
      audit_dir_label: "Target Path (Folder or File)",
      audit_btn_run: "Audit Folder",
      audit_btn_editor: "Audit Current Editor",
      audit_kpi_files: "Files Scanned",
      audit_kpi_score: "Avg. Compatibility",
      audit_kpi_diff: "Overall Difficulty",
      audit_kpi_risk: "High-Risk Files",
      audit_th_file: "File",
      audit_th_lang: "Language",
      audit_th_score: "Score (0–100)",
      audit_th_diff: "Difficulty",
      audit_th_issues: "Detected Risks",
      audit_empty: "Select a folder or click Audit Current Editor to scan migration readiness.",
      diff_low: "Low",
      diff_medium: "Medium",
      diff_high: "High",
      audit_clean: "Clean — no major risks",
      audit_err: "Audit failed",
      explain_label: "Explain",
      explain_title: "Highlight & explain why constructs were translated this way",
      explain_cat_zero_copy: "Zero-Copy",
      explain_cat_exception: "Error Handling",
      explain_cat_concurrency: "Concurrency",
      explain_cat_raii: "RAII / Ownership",
      explain_cat_mutability: "Mutability",
      explain_cat_polymorphism: "Polymorphism",
      bench_explorer_title: "Example & Benchmark Explorer",
      bench_current_btn: "Benchmark Current Code",
      bench_search_placeholder: "Filter examples",
      bench_empty_hint: "Select an example from the left or click \"Benchmark Current Code\" to compare C++ vs Rust compile time, execution speed, and binary size.",
      bench_cat_all: "All",
      bench_btn_load: "Load",
      bench_btn_run: "Benchmark",
      bench_running: "Running",
      bench_transpile_time: "Transpile: {us} µs",
      bench_verified_ok: "Verified",
      bench_verified_fail: "Failed",
      cmd_palette_title: "Command Palette (⌘K)",
      cmd_palette_label: "Command Palette",
      cmd_search_hint: "Search",
      cmd_placeholder: "Jump to view, action, or example",
      cmd_cat_view: "View",
      cmd_cat_action: "Action",
      cmd_cat_example: "Example",
      cmd_toggle_theme: "Toggle Dark / Light Theme",
      cmd_toggle_lang: "Switch UI Language (EN / TR)",
      cmd_open_settings: "Open Transpiler Settings",
      cmd_toggle_explain: "Toggle Explain Mode",
      cmd_toggle_live: "Toggle Live Mode",
      spine_resize_title: "Drag to resize · Double-click to reset",
    },
    tr: {
      brand_sub: "C++ ↔ Rust Stüdyo",
      aria_views: "Görünümler",
      aria_ui_lang: "Arayüz Dili",
      aria_mode: "Çalışma Modu",
      aria_example: "Örnek Kod Seç",
      aria_proj_example: "Proje Örneği Seç",
      aria_output_tabs: "Üretilen Modül Dosyaları",
      nav_group_studio: "Stüdyo",
      nav_group_analysis: "Analiz",
      sidebar_toggle_title: "Kenar çubuğunu aç/kapat (⌘B)",
      nav_transpiler: "Dönüştürücü",
      nav_ir: "IR İnceleyici",
      nav_graph: "Bağımlılık Grafiği",
      nav_diff: "Karşılaştır",
      nav_audit: "Denetim",
      nav_benchmark: "Kıyaslama",
      nav_batch: "Toplu Çeviri",
      live_title: "Yazarken anlık çevir (120ms debounce)",
      live_label: "Canlı Çeviri",
      theme_title: "Tema Değiştir (Koyu / Açık)",
      theme_aria: "Tema Değiştir",
      mode_single: "Tek Dosya",
      mode_project: "Çoklu Dosya",
      swap_title: "Dilleri Değiştir",
      example_placeholder: "Örnek yükle",
      open_file: "Dosya Aç",
      proj_example_placeholder: "Proje örneği",
      select_files: "Dosyalar Seç",
      select_folder: "Klasör Seç",
      new_file: "+ Yeni Dosya",
      btn_transpile: "Çevir",
      btn_verify: "Derle & Doğrula",
      verify_title: "Derle ve Çıktıları Karşılaştır (Ctrl/Cmd + Shift + Enter)",
      drop_hint: ".cpp / .h / .rs dosyalarını veya proje klasörünü buraya bırakın",
      btn_clear: "Temizle",
      project_files: "Proje Dosyaları",
      editor_placeholder: "C++ veya Rust kodunuzu buraya yazın veya sürükleyip bırakın",
      btn_copy: "Kopyala",
      btn_copied: "Kopyalandı",
      btn_download: "İndir",
      btn_download_zip: "ZIP İndir",
      btn_close: "Kapat",
      orig_stdout_label: "Orijinal Çıktı (stdout)",
      target_stdout_label: "Çevrilen Çıktı (stdout)",
      stat_parse: "Parse",
      stat_pass: "Analiz",
      stat_codegen: "Kod Üretimi",
      stat_total: "Toplam",
      stat_items: "IR Öğe",
      status_ready: "Hazır",
      status_ok: "Çeviri başarılı",
      status_err: "Çeviri hatası",
      status_conn_err: "Sunucu bağlantı hatası",
      status_proj_ok: "Proje çevirisi başarılı",
      status_proj_err: "Proje çeviri hatası",
      ir_title: "Ara Temsil (IR) Ağacı",
      btn_refresh: "Yenile",
      btn_copy_ir: "IR Kopyala",
      ir_empty: "IR görüntülemek için Dönüştürücü sekmesine kod girin",
      ir_err: "Hata",
      ir_conn_err: "Bağlantı hatası",
      batch_presets: "Hazır yollar",
      batch_in_label: "Girdi Klasörü",
      batch_out_label: "Çıktı Klasörü",
      batch_pick_in_title: "Girdi Klasörünü Seçin",
      batch_pick_out_title: "Çıktı Klasörünü Seçin",
      batch_pick_hint: "Klasör seçmek için tıklayın",
      batch_pick_err: "Klasör seçici açılamadı",
      batch_to_auto: "Otomatik",
      batch_proj_mode: "Çoklu Dosya Projesi",
      proj_dir_err: "Proje klasörü yüklenemedi",
      batch_to_label: "Hedef Dil",
      btn_run_batch: "Toplu Çalıştır",
      btn_running: "Çalıştırılıyor...",
      kpi_total: "Toplam Dosya",
      kpi_passed: "Başarılı",
      kpi_avg: "Ort. Çeviri",
      th_file: "Dosya",
      th_output: "Çıktı",
      th_status: "Durum",
      th_time: "Çeviri Süresi",
      th_compile: "Derleme (Orijinal / Hedef)",
      batch_empty: "Toplu çeviri çalıştırmak için yukarıdaki butona tıklayın.",
      meta_lines_chars: "{lines} satır · {chars} krk",
      src_pane: "Kaynak Kod ({lang})",
      dst_pane: "Çevrilen Kod ({lang})",
      src_file_pane: "Kaynak: {path}",
      dst_file_pane: "Çıktı: {path}",
      ir_source: "Kaynak: {lang}",
      cpp_examples_group: "C++ → Rust Örnekleri",
      rs_examples_group: "Rust → C++20 Örnekleri",
      multi_file_tag: "Çoklu Dosya",
      verify_enter_code: "Doğrulamak için önce kod girin.",
      verify_compiling: "Derleniyor",
      verify_proj_compiling: "Proje derleniyor",
      verify_err_pill: "Hata",
      verify_pass_pill: "Doğrulandı",
      verify_fail_pill: "Doğrulama başarısız",
      verify_conn_pill: "Bağlantı hatası",
      verify_unknown_err: "Bilinmeyen hata",
      verify_mismatch: "Çıktı uyuşmazlığı",
      verify_empty_out: "(boş çıktı)",
      verify_times_single: "Orijinal: {orig}ms · Hedef: {target}ms",
      verify_times_proj: "C++20: {orig}ms · Rust Crate: {target}ms",
      verify_pass_toast: "Derleme ve çıktı doğrulaması başarılı",
      verify_proj_pass_toast: "Çoklu dosya derleme ve çıktı doğrulaması başarılı",
      verify_proj_enter: "Doğrulamak için önce proje dosyaları yükleyin.",
      ex_load_fail: "Örnek yüklenemedi",
      ex_load_err: "Örnek yüklenirken hata oluştu",
      proj_load_fail: "Proje örneği yüklenemedi",
      proj_load_err: "Proje örneği yüklenirken hata oluştu",
      file_loaded: "{name} yüklendi",
      files_loaded: "{count} dosya yüklendi",
      no_cpp_files: "Desteklenen .h/.hpp/.cpp dosyası bulunamadı",
      copied_code: "Çevrilen kod panoya kopyalandı",
      copied_ir: "IR çıktısı panoya kopyalandı",
      batch_err: "Toplu çeviri hatası",
      batch_done: "Toplu işlem tamamlandı: {passed}/{total} başarılı",
      batch_conn_err: "Toplu işlem sırasında bağlantı hatası",
      pill_verified: "Doğrulandı",
      pill_transpiled: "Çevrildi",
      pill_error: "Hata",
      remove_file: "Dosyayı Kaldır",
      chip_modules: "Modüller",
      chip_guards: "Header Guard",
      chip_fdecl: "Forward Decl",
      chip_cycles: "Döngüsel Bağ",
      cycles_resolved: "{count} çözüldü",
      items_files: "{count} dosya",
      prompt_new_file: "Yeni dosya adı (.h, .hpp, .cpp veya .rs)",
      new_file_modal_title: "Proje Dosyası Oluştur",
      new_file_create_btn: "Dosya Oluştur",
      zip_transpile_first: "İndirmek için önce projeyi çevirin",
      zip_create_fail: "ZIP oluşturulamadı",
      zip_dl_fail: "ZIP indirilemedi",
      zip_dl_ok: "Rust projesi ZIP olarak indirildi",
      zip_dl_err: "ZIP indirme sırasında hata oluştu",
      settings_title: "Ayarlar ve Güncellemeler",
      settings_heading: "Çevirici Ayarları",
      setting_cpp_std: "Hedef C++ Standardı",
      setting_auto_format: "Çıktıyı otomatik biçimlendir (rustfmt / clang-format)",
      setting_strict_safe: "Katı Güvenli Rust puanlaması",
      setting_preserve_comments: "Oluşturulan dosya üst yorumunu ekle",
      btn_check_update: "Güncellemeleri Denetle",
      btn_format: "Biçimlendir",
      fmt_ok: "{tool} ile biçimlendirildi",
      fmt_unavailable: "Biçimlendirici kullanılamadı ({msg})",
      update_checking: "GitHub Releases kontrol ediliyor...",
      update_latest: "En güncel sürümdesiniz (v{version}).",
      update_avail: "Yeni sürüm mevcut: {latest} (mevcut v{current})",
      update_err: "Güncelleme kontrol edilemedi: {err}",
      update_open_btn: "Sürüm Sayfasını Aç",
      update_offline: "Çevrimdışı — güncelleme kontrolü atlandı.",
      update_modal_title: "Yeni Güncelleme Mevcut",
      update_notes_heading: "{version} Sürümündeki Yenilikler",
      update_notes_empty: "Hata düzeltmeleri, performans iyileştirmeleri ve kararlılık güncellemeleri.",
      update_view_github: "GitHub'da Gör",
      update_btn_skip: "Bu Sürümü Atla",
      update_btn_later: "Sonra Hatırlat",
      update_btn_install: "Güncellemeyi Kur",
      update_btn_install_now: "Kur ve Yeniden Başlat",
      update_btn_retry: "Tekrar Dene",
      update_btn_open_release: "GitHub'dan İndir",
      update_stage_starting: "Güncelleme hazırlanıyor...",
      update_stage_downloading: "Güncelleme paketi indiriliyor...",
      update_stage_extracting: "Güncelleme paketi açılıyor...",
      update_stage_installing: "Güncelleme kuruluyor...",
      update_stage_restarting: "Güncelleme kuruldu. OxideBridge yeniden başlatılıyor",
      update_stage_opened_installer: "Kurulum paketi açıldı. Güncellemeyi tamamlamak için pencereyi izleyin.",
      update_install_err: "Güncelleme başarısız: {err}",
      update_skipped_toast: "{version} sürümü atlandı. Bir sonraki sürümde tekrar bilgilendirileceksiniz.",
      bench_compile: "Derleme Süresi",
      bench_runtime: "Çalışma Süresi",
      bench_size: "Binary Boyutu",
      quality_safety: "Güvenli",
      quality_modernity: "Modern",
      proj_cpp_group: "C++ → Rust Crate",
      proj_rs_group: "Rust Crate → C++",
      rust_crate_badge: "Rust Crate",
      cpp_proj_badge: "C++ Projesi",
      setting_naming_style: "İsimlendirme Stili",
      naming_preserve: "Koru (Orijinal)",
      naming_idiomatic: "İdiyomatik (snake / camel)",
      verify_fuzz_bounds: "Sınır Değerler",
      verify_fuzz_title: "Sınır değerleri test et (0, -1, 1, INT_MAX, INT_MIN, boş)",
      verify_sanitizers: "Sanitizers",
      verify_sanitizers_title: "C++ ASan/UBSan ve Rust Miri (kuruluysa) çalıştır",
      verify_inputs_placeholder: "stdin senaryoları (ör. 5 | 42)",
      quick_fixes_heading: "Otomatik İyileştirme Önerileri",
      apply_fix_btn: "Uygula",
      fix_applied_toast: "Düzeltme uygulandı",
      graph_title: "Etkileşimli Bağımlılık Grafiği",
      graph_legend_dep: "Include / Mod",
      graph_legend_cycle: "Çözülen Döngü",
      graph_reset: "Sıfırla",
      graph_empty_hint: "#include / mod bağımlılıklarını ve çözülen döngüsel bağımlılıkları görselleştirmek için Çoklu Dosya projesi yükleyin.",
      graph_load_sample: "Örnek Proje Yükle",
      graph_kind: "Tür",
      graph_cycle: "Döngü",
      graph_cycle_yes: "Evet (Çözüldü)",
      graph_cycle_no: "Hayır",
      graph_depends_on: "Bağımlılıkları",
      graph_used_by: "Kullananlar",
      graph_none: "Yok",
      graph_nodes_edges: "{nodes} düğüm · {edges} kenar",
      close_label: "Kapat",
      diff_preset_cppstd: "C++17 vs C++23",
      diff_preset_strict: "Katı Güvenlik: Kapalı vs Açık",
      diff_preset_naming: "İsimlendirme: Koru vs İdiyomatik",
      diff_preset_exc: "C++ İstisnaları: Kapalı vs Açık",
      btn_compare: "Karşılaştır",
      diff_config_a: "Yapılandırma A (Sol)",
      diff_config_b: "Yapılandırma B (Sağ)",
      diff_strict_short: "Katı Güvenlik",
      diff_exc_short: "C++ İstisnaları",
      diff_empty: "Ayarlar arası farkları görmek için Dönüştürücüye kod girip Karşılaştır'a tıklayın.",
      diff_only_changes: "Sadece Değişiklikler",
      diff_unchanged_hunk: "değişmeyen satır — genişletmek için tıkla",
      diff_identical_note: "Her iki yapılandırma için üretilen kod aynı (+0 / -0). Not: Katı Güvenlik C++ → Rust yönünü, C++17/20/23 ve C++ İstisnaları Rust → C++ yönünü, İsimlendirme ise idiyomatik olmayan adları etkiler.",
      setting_cpp_exceptions: "Rust Result → C++ try/catch istisnaları",
      verify_auto_heal: "Otomatik Onar",
      verify_auto_heal_title: "Yaygın derleme hatalarını otomatik onar (en fazla 3 deneme)",
      heal_applied_heading: "Otomatik Onarım Uygulandı ({attempts} denemede {count} düzeltme):",
      audit_title: "Geçiş Hazırlık ve Risk Denetimi",
      audit_dir_label: "Hedef Yol (Klasör veya Dosya)",
      audit_btn_run: "Klasörü Denetle",
      audit_btn_editor: "Aktif Kodu Denetle",
      audit_kpi_files: "Taranan Dosya",
      audit_kpi_score: "Ort. Uyumluluk",
      audit_kpi_diff: "Genel Zorluk",
      audit_kpi_risk: "Yüksek Riskli Dosya",
      audit_th_file: "Dosya",
      audit_th_lang: "Dil",
      audit_th_score: "Skor (0–100)",
      audit_th_diff: "Zorluk",
      audit_th_issues: "Tespit Edilen Riskler",
      audit_empty: "Geçiş hazırlığını taramak için bir klasör seçin veya Aktif Kodu Denetle'ye tıklayın.",
      diff_low: "Düşük",
      diff_medium: "Orta",
      diff_high: "Yüksek",
      audit_clean: "Temiz — önemli risk yok",
      audit_err: "Denetim hatası",
      explain_label: "Açıklama",
      explain_title: "Yapıların neden bu şekilde çevrildiğini vurgula ve açıkla",
      explain_cat_zero_copy: "Sıfır Kopya",
      explain_cat_exception: "Hata Yönetimi",
      explain_cat_concurrency: "Eşzamanlılık",
      explain_cat_raii: "RAII / Sahiplik",
      explain_cat_mutability: "Değiştirilebilirlik",
      explain_cat_polymorphism: "Çok Biçimlilik",
      bench_explorer_title: "Örnek ve Kıyaslama Gezgini",
      bench_current_btn: "Aktif Kodu Kıyasla",
      bench_search_placeholder: "Örneklerde ara",
      bench_empty_hint: "C++ ve Rust derleme süresi, çalışma hızı ve ikili dosya boyutunu kıyaslamak için soldan bir örnek seçin veya \"Aktif Kodu Kıyasla\"ya tıklayın.",
      bench_cat_all: "Tümü",
      bench_btn_load: "Yükle",
      bench_btn_run: "Kıyasla",
      bench_running: "Çalıştırılıyor",
      bench_transpile_time: "Çeviri: {us} µs",
      bench_verified_ok: "Doğrulandı",
      bench_verified_fail: "Başarısız",
      cmd_palette_title: "Komut Paleti (⌘K)",
      cmd_palette_label: "Komut Paleti",
      cmd_search_hint: "Ara",
      cmd_placeholder: "Görünüm, işlem veya örneğe git",
      cmd_cat_view: "Görünüm",
      cmd_cat_action: "İşlem",
      cmd_cat_example: "Örnek",
      cmd_toggle_theme: "Koyu / Açık Temayı Değiştir",
      cmd_toggle_lang: "Arayüz Dilini Değiştir (EN / TR)",
      cmd_open_settings: "Çevirici Ayarlarını Aç",
      cmd_toggle_explain: "Açıklama Modunu Aç/Kapat",
      cmd_toggle_live: "Canlı Çeviri Modunu Aç/Kapat",
      spine_resize_title: "Boyutlandırmak için sürükleyin · Sıfırlamak için çift tıklayın",
    },
  };

  const state = {
    uiLang: localStorage.getItem("oxide_ui_lang") === "tr" ? "tr" : "en",
    mode: "single",
    from: "cpp",
    to: "rust",
    activeView: "transpiler",
    liveMode: true,
    examples: [],
    projectExamples: [],
    projectName: "oxide_project",
    projectFiles: [],
    activeInputPath: null,
    projectOutputFiles: [],
    activeOutputPath: null,
    projectAnalysis: null,
    abortCtrl: null,
    debounceTimer: null,
    lastResultCode: "",
    sourceMap: [],
    irNodes: [],
    explanations: [],
    explainMode: false,
    exampleCategories: [],
    benchCategory: "all",
    benchHistory: [],
    activeIrId: null,
    singleCode: "",
    singleFrom: "cpp",
    singleTo: "rust",
    projectFrom: "cpp",
    projectTo: "rust",
    cppStd: localStorage.getItem("oxide_cpp_std") || "c++20",
    namingStyle: localStorage.getItem("oxide_naming_style") || "preserve",
    autoFormat: localStorage.getItem("oxide_auto_format") === "true",
    strictSafe: localStorage.getItem("oxide_strict_safe") === "true",
    preserveComments: localStorage.getItem("oxide_preserve_comments") !== "false",
    cppExceptions: localStorage.getItem("oxide_cpp_exceptions") === "true",
    lastQuality: null,
    pendingUpdate: null,
    updateInstalling: false,
    updatePollTimer: null,
  };

  // DOM refs
  const appShell = document.getElementById("app-shell");
  const railBrand = document.getElementById("rail-brand");
  const sidebarToggleBtn = document.getElementById("sidebar-toggle-btn");
  const sidebarVersionLabel = document.getElementById("sidebar-version-label");
  const topbarViewName = document.getElementById("topbar-view-name");
  const topbarModeCapsule = document.getElementById("topbar-mode-capsule");
  const navTabs = document.querySelectorAll(".nav-tab");
  const navIndicator = document.getElementById("nav-indicator");
  const views = document.querySelectorAll(".view");
  const themeToggle = document.getElementById("theme-toggle");
  const settingsToggle = document.getElementById("settings-toggle");
  const settingsDrawer = document.getElementById("settings-drawer");
  const closeSettingsBtn = document.getElementById("close-settings-btn");
  const settingCppStd = document.getElementById("setting-cpp-std");
  const settingNamingStyle = document.getElementById("setting-naming-style");
  const settingAutoFormat = document.getElementById("setting-auto-format");
  const settingStrictSafe = document.getElementById("setting-strict-safe");
  const settingPreserveComments = document.getElementById("setting-preserve-comments");
  const settingCppExceptions = document.getElementById("setting-cpp-exceptions");
  const appVersionChip = document.getElementById("app-version-chip");
  const checkUpdateBtn = document.getElementById("check-update-btn");
  const updateStatus = document.getElementById("update-status");
  const updateModalBackdrop = document.getElementById("update-modal-backdrop");
  const updateModalClose = document.getElementById("update-modal-close");
  const updateVerCurrent = document.getElementById("update-ver-current");
  const updateVerLatest = document.getElementById("update-ver-latest");
  const updateMetaChip = document.getElementById("update-meta-chip");
  const updateNotesHeading = document.getElementById("update-notes-heading");
  const updateGithubLink = document.getElementById("update-github-link");
  const updateNotesContent = document.getElementById("update-notes-content");
  const updateProgressWrap = document.getElementById("update-progress-wrap");
  const updateProgressLabel = document.getElementById("update-progress-label");
  const updateProgressPct = document.getElementById("update-progress-pct");
  const updateProgressBar = document.getElementById("update-progress-bar");
  const updateErrorBox = document.getElementById("update-error-box");
  const updateSkipBtn = document.getElementById("update-skip-btn");
  const updateLaterBtn = document.getElementById("update-later-btn");
  const updateInstallBtn = document.getElementById("update-install-btn");
  const liveToggle = document.getElementById("live-mode-toggle");

  const modeSingleBtn = document.getElementById("mode-single-btn");
  const modeProjectBtn = document.getElementById("mode-project-btn");
  const singleControls = document.getElementById("single-controls");
  const projectControls = document.getElementById("project-controls");
  const projFromBadge = document.getElementById("proj-from-badge");
  const projToBadge = document.getElementById("proj-to-badge");
  const projectSwapBtn = document.getElementById("project-swap-btn");
  const projectExampleSelect = document.getElementById("project-example-select");
  const multiFileUpload = document.getElementById("multi-file-upload");
  const selectProjectFolderBtn = document.getElementById("select-project-folder-btn");
  const folderUpload = document.getElementById("folder-upload");
  const addProjectFileBtn = document.getElementById("add-project-file-btn");
  const fileSidebar = document.getElementById("file-sidebar");
  const projectFileCount = document.getElementById("project-file-count");
  const projectFileList = document.getElementById("project-file-list");
  const projectAnalysisBar = document.getElementById("project-analysis-bar");
  const outputTabs = document.getElementById("output-tabs");
  const downloadZipBtn = document.getElementById("download-zip-btn");

  const fromBadge = document.getElementById("from-badge");
  const toBadge = document.getElementById("to-badge");
  const swapBtn = document.getElementById("swap-lang-btn");
  const exampleSelect = document.getElementById("example-select");
  const fileUpload = document.getElementById("file-upload");
  const transpileBtn = document.getElementById("transpile-btn");
  const verifyBtn = document.getElementById("verify-btn");

  const bridgeSpine = document.getElementById("bridge-spine");
  const spineSwapBtn = document.getElementById("spine-swap-btn");
  const bridgeBeacon = document.getElementById("bridge-beacon");

  const srcEditor = document.getElementById("src-editor");
  const srcHighlight = document.getElementById("src-highlight");
  const srcHighlightCode = document.getElementById("src-highlight-code");
  const srcGutter = document.getElementById("src-gutter");
  const srcMeta = document.getElementById("src-meta");
  const srcDot = document.getElementById("src-dot");
  const srcPaneLabel = document.getElementById("src-pane-label");
  const clearBtn = document.getElementById("clear-btn");

  const dstHighlight = document.getElementById("dst-highlight");
  const dstHighlightCode = document.getElementById("dst-highlight-code");
  const dstGutter = document.getElementById("dst-gutter");
  const dstMeta = document.getElementById("dst-meta");
  const dstDot = document.getElementById("dst-dot");
  const dstPaneLabel = document.getElementById("dst-pane-label");
  const formatBtn = document.getElementById("format-btn");
  const copyBtn = document.getElementById("copy-btn");
  const downloadBtn = document.getElementById("download-btn");
  const explainCountBadge = document.getElementById("explain-count-badge");

  const dropZone = document.getElementById("drop-zone");
  const verifyDrawer = document.getElementById("verify-drawer");
  const verifyProgress = document.getElementById("verify-progress");
  const verifyStatusPill = document.getElementById("verify-status-pill");
  const verifyTimes = document.getElementById("verify-times");
  const benchmarkGrid = document.getElementById("benchmark-grid");
  const stdoutGrid = document.getElementById("stdout-grid");
  const origStdout = document.getElementById("orig-stdout");
  const targetStdout = document.getElementById("target-stdout");
  const verifyErrorBox = document.getElementById("verify-error-box");
  const closeVerifyBtn = document.getElementById("close-verify-btn");

  const statParse = document.getElementById("stat-parse");
  const statPass = document.getElementById("stat-pass");
  const statCodegen = document.getElementById("stat-codegen");
  const statTotal = document.getElementById("stat-total");
  const statItems = document.getElementById("stat-items");
  const sparkParse = document.getElementById("tel-spark-parse");
  const sparkPass = document.getElementById("tel-spark-pass");
  const sparkCodegen = document.getElementById("tel-spark-codegen");
  const qualityBadge = document.getElementById("quality-badge");
  const qualityPopover = document.getElementById("quality-popover");
  const transpileStatus = document.getElementById("transpile-status");

  const irOutput = document.getElementById("ir-output");
  const irLangChip = document.getElementById("ir-lang-chip");
  const refreshIrBtn = document.getElementById("refresh-ir-btn");
  const copyIrBtn = document.getElementById("copy-ir-btn");

  const batchIn = document.getElementById("batch-in");
  const batchOut = document.getElementById("batch-out");
  const batchTo = document.getElementById("batch-to");
  const batchVerify = document.getElementById("batch-verify");
  const runBatchBtn = document.getElementById("run-batch-btn");
  const batchKpis = document.getElementById("batch-kpis");
  const kpiTotal = document.getElementById("kpi-total");
  const kpiPassed = document.getElementById("kpi-passed");
  const kpiAvg = document.getElementById("kpi-avg");
  const batchTbody = document.getElementById("batch-tbody");
  const toastContainer = document.getElementById("toast-container");

  function t(key, vars = {}) {
    const dict = I18N[state.uiLang] || I18N.en;
    let str = dict[key] ?? I18N.en[key] ?? key;
    for (const [k, v] of Object.entries(vars)) {
      str = str.replaceAll(`{${k}}`, String(v));
    }
    return str;
  }

  function updatePolarityAttr() {
    if (!appShell) return;
    appShell.dataset.dir = state.from === "rust" ? "rust-to-cpp" : "cpp-to-rust";
  }

  function triggerBridgePulse() {
    if (bridgeSpine) {
      bridgeSpine.classList.remove("pulsing");
      void bridgeSpine.offsetWidth;
      bridgeSpine.classList.add("pulsing");
    }
  }

  function updateSparkBar(parseUs, passUs, codegenUs) {
    if (!sparkParse || !sparkPass || !sparkCodegen) return;
    const sum = Math.max(1, (parseUs || 0) + (passUs || 0) + (codegenUs || 0));
    const p1 = Math.max(8, Math.round(((parseUs || 0) / sum) * 100));
    const p2 = Math.max(8, Math.round(((passUs || 0) / sum) * 100));
    const p3 = Math.max(8, 100 - p1 - p2);
    sparkParse.style.width = `${p1}%`;
    sparkPass.style.width = `${p2}%`;
    sparkCodegen.style.width = `${p3}%`;
  }

  function updateTopbarBreadcrumb() {
    if (topbarViewName) {
      const keyMap = {
        transpiler: "nav_transpiler",
        ir: "nav_ir",
        graph: "nav_graph",
        diff: "nav_diff",
        audit: "nav_audit",
        benchmark: "nav_benchmark",
        batch: "nav_batch",
      };
      topbarViewName.textContent = t(keyMap[state.activeView] || "nav_transpiler");
    }
    if (topbarModeCapsule) {
      topbarModeCapsule.classList.toggle("hidden", state.activeView !== "transpiler");
    }
  }

  function applyUiLanguage(lang) {
    state.uiLang = lang === "tr" ? "tr" : "en";
    localStorage.setItem("oxide_ui_lang", state.uiLang);
    document.documentElement.lang = state.uiLang;

    document.querySelectorAll(".ui-lang-btn").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.uiLang === state.uiLang);
    });

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });
    document.querySelectorAll("[data-i18n-title]").forEach((el) => {
      el.title = t(el.dataset.i18nTitle);
    });
    document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
      el.placeholder = t(el.dataset.i18nPlaceholder);
    });
    document.querySelectorAll("[data-i18n-aria]").forEach((el) => {
      el.setAttribute("aria-label", t(el.dataset.i18nAria));
    });

    const cppGrp = exampleSelect.querySelector('optgroup[data-group="cpp"]');
    const rsGrp = exampleSelect.querySelector('optgroup[data-group="rust"]');
    if (cppGrp) cppGrp.label = t("cpp_examples_group");
    if (rsGrp) rsGrp.label = t("rs_examples_group");

    const projCppGrp = projectExampleSelect.querySelector('optgroup[data-group="proj-cpp"]');
    const projRsGrp = projectExampleSelect.querySelector('optgroup[data-group="proj-rust"]');
    if (projCppGrp) projCppGrp.label = t("proj_cpp_group");
    if (projRsGrp) projRsGrp.label = t("proj_rs_group");

    Array.from(projectExampleSelect.options).forEach((opt) => {
      if (opt.dataset.projName) {
        opt.textContent = `${opt.dataset.projName} (${t("multi_file_tag")})`;
      }
    });

    syncLangUI();
    syncProjectLangUI();
    updateTopbarBreadcrumb();
    renderQualityBadge(state.lastQuality);
    renderTarget(state.lastResultCode);
    renderBenchExplorer();
    if (state.pendingUpdate) {
      refreshUpdateModalText();
    }
    if (state.mode === "project") {
      renderProjectFileList();
      renderProjectAnalysis();
      if (state.activeInputPath) {
        srcPaneLabel.textContent = t("src_file_pane", { path: state.activeInputPath });
      }
      if (state.activeOutputPath) {
        dstPaneLabel.textContent = t("dst_file_pane", { path: state.activeOutputPath });
      }
    }
    moveNavIndicator(document.querySelector(".nav-tab.active"));
  }

  document.querySelectorAll(".ui-lang-btn").forEach((btn) => {
    btn.addEventListener("click", () => applyUiLanguage(btn.dataset.uiLang));
  });

  // --- Utilities ---
  function toast(msg, kind = "ok") {
    const el = document.createElement("div");
    el.className = `toast ${kind}`;
    el.textContent = msg;
    toastContainer.appendChild(el);
    setTimeout(() => {
      el.style.opacity = "0";
      el.style.transform = "translateY(6px)";
      el.style.transition = "opacity 160ms ease, transform 160ms ease";
      setTimeout(() => el.remove(), 170);
    }, 2400);
  }

  function escapeHtml(str) {
    return String(str)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
  }

  const CPP_KW = new Set([
    "int","long","short","char","bool","float","double","void","unsigned","signed","auto",
    "const","constexpr","static","struct","class","enum","public","private","protected",
    "if","else","for","while","do","switch","case","default","break","continue","return",
    "true","false","nullptr","using","namespace","this","static_cast","include","try","catch","throw"
  ]);
  const RUST_KW = new Set([
    "fn","let","mut","const","struct","enum","impl","pub","use","mod","if","else","while",
    "for","in","loop","match","return","break","continue","as","true","false","self","Self",
    "Some","None","Ok","Err","ref"
  ]);
  const TYPES = new Set([
    "i8","i16","i32","i64","isize","u8","u16","u32","u64","usize","f32","f64",
    "String","str","Vec","HashMap","BTreeMap","Option","Result","Cow","Arc","Mutex",
    "size_t","int32_t","int64_t","uint32_t","uint64_t","std","string","string_view","vector","span",
    "unordered_map","map","optional"
  ]);

  function highlightCode(code, lang) {
    const kwSet = lang === "rust" ? RUST_KW : CPP_KW;
    const escaped = escapeHtml(code);
    const tokenRe = /(\/\/[^\n]*|\/\*[\s\S]*?\*\/|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\b\d+(?:\.\d+)?(?:[uif]\d+)?\b|\b[A-Za-z_][A-Za-z0-9_]*!?)/g;
    let out = escaped.replace(tokenRe, (m) => {
      if (m.startsWith("//") || m.startsWith("/*")) {
        return `<span class="tok-com">${m}</span>`;
      }
      if (m.startsWith('"') || m.startsWith("'")) {
        return `<span class="tok-str">${m}</span>`;
      }
      if (/^\d/.test(m)) {
        return `<span class="tok-num">${m}</span>`;
      }
      if (m.endsWith("!")) {
        return `<span class="tok-mac">${m}</span>`;
      }
      if (kwSet.has(m)) {
        return `<span class="tok-kw">${m}</span>`;
      }
      if (TYPES.has(m)) {
        return `<span class="tok-ty">${m}</span>`;
      }
      return m;
    });
    if (out.endsWith("\n")) out += " ";
    return out;
  }

  function updateGutter(gutterEl, text) {
    const lines = text.split("\n").length;
    let buf = "";
    for (let i = 1; i <= lines; i++) {
      buf += i === lines ? `${i}` : `${i}\n`;
    }
    gutterEl.textContent = buf;
    return lines;
  }

  function wrapHighlightedLines(html) {
    const parts = html.split("\n");
    return parts
      .map((lineHtml, idx) => `<span class="code-line" data-line="${idx + 1}">${lineHtml || " "}</span>`)
      .join("\n");
  }

  function updateBridgeBeacon(srcLine) {
    if (!bridgeBeacon || !bridgeSpine) return;
    if (!srcLine) {
      bridgeBeacon.classList.add("hidden");
      return;
    }
    const lineH = 20;
    const y = Math.max(24, Math.min(bridgeSpine.clientHeight - 24, 16 + (srcLine - 1) * lineH - srcEditor.scrollTop + 40));
    bridgeBeacon.style.top = `${y}px`;
    bridgeBeacon.classList.remove("hidden");
  }

  function applySourceMapHighlight(srcRange, dstRange, irId) {
    state.activeIrId = irId || null;
    srcHighlightCode.querySelectorAll(".code-line.map-active").forEach((el) => el.classList.remove("map-active"));
    dstHighlightCode.querySelectorAll(".code-line.map-active").forEach((el) => el.classList.remove("map-active"));
    if (srcRange) {
      for (let l = srcRange[0]; l <= srcRange[1]; l++) {
        const el = srcHighlightCode.querySelector(`.code-line[data-line="${l}"]`);
        if (el) el.classList.add("map-active");
      }
      updateBridgeBeacon(srcRange[0]);
    } else {
      updateBridgeBeacon(null);
    }
    if (dstRange) {
      let firstDst = null;
      for (let l = dstRange[0]; l <= dstRange[1]; l++) {
        const el = dstHighlightCode.querySelector(`.code-line[data-line="${l}"]`);
        if (el) {
          el.classList.add("map-active");
          if (!firstDst) firstDst = el;
        }
      }
      if (firstDst) {
        const dstPre = document.getElementById("dst-highlight");
        if (dstPre) {
          const lineH = 21;
          dstPre.scrollTop = Math.max(0, (dstRange[0] - 4) * lineH);
        }
      }
    }
    irOutput.querySelectorAll(".ir-node-row.map-active").forEach((el) => el.classList.remove("map-active"));
    if (irId) {
      irOutput.querySelectorAll(`.ir-node-row[data-ir-id="${CSS.escape(irId)}"]`).forEach((el) => {
        el.classList.add("map-active");
      });
    }
  }

  function highlightBySourceLine(lineNo) {
    if (!state.sourceMap || state.sourceMap.length === 0) return;
    let best = null;
    for (const m of state.sourceMap) {
      if (lineNo >= m.src_start_line && lineNo <= m.src_end_line) {
        if (!best || (m.src_end_line - m.src_start_line) < (best.src_end_line - best.src_start_line)) {
          best = m;
        }
      }
    }
    if (best) {
      applySourceMapHighlight(
        [best.src_start_line, best.src_end_line],
        [best.dst_start_line, best.dst_end_line],
        best.ir_id
      );
    }
  }

  function highlightByTargetLine(lineNo) {
    if (!state.sourceMap || state.sourceMap.length === 0) return;
    let best = null;
    for (const m of state.sourceMap) {
      if (lineNo >= m.dst_start_line && lineNo <= m.dst_end_line) {
        if (!best || (m.dst_end_line - m.dst_start_line) < (best.dst_end_line - best.dst_start_line)) {
          best = m;
        }
      }
    }
    if (best) {
      applySourceMapHighlight(
        [best.src_start_line, best.src_end_line],
        [best.dst_start_line, best.dst_end_line],
        best.ir_id
      );
    }
  }

  function renderSource() {
    const code = srcEditor.value;
    srcHighlightCode.innerHTML = wrapHighlightedLines(highlightCode(code, state.from));
    const lines = updateGutter(srcGutter, code);
    srcMeta.textContent = t("meta_lines_chars", { lines, chars: code.length });
  }

  function renderTarget(code) {
    state.lastResultCode = code;
    dstHighlightCode.innerHTML = wrapHighlightedLines(highlightCode(code, state.to));
    const lines = updateGutter(dstGutter, code);
    dstMeta.textContent = t("meta_lines_chars", { lines, chars: code.length });
    applyExplainMarkers();
  }

  const explainToggle = document.getElementById("explain-mode-toggle");
  const explainPopover = document.getElementById("explain-popover");

  function applyExplainMarkers() {
    const count = (state.explanations || []).length;
    if (explainCountBadge) {
      explainCountBadge.textContent = String(count);
      explainCountBadge.classList.toggle("hidden", count === 0);
    }
    const lineEls = dstHighlightCode.querySelectorAll(".code-line");
    lineEls.forEach((el) => {
      el.classList.remove("explain-line");
      delete el.dataset.explainIdx;
    });
    if (!state.explainMode || !state.explanations || count === 0) {
      if (explainPopover) explainPopover.classList.add("hidden");
      return;
    }
    state.explanations.forEach((exp, idx) => {
      for (let ln = exp.target_line_start; ln <= exp.target_line_end; ln++) {
        const el = lineEls[ln - 1];
        if (el) {
          el.classList.add("explain-line");
          el.dataset.explainIdx = String(idx);
        }
      }
    });
  }

  function showExplainPopover(exp, anchorEl) {
    if (!explainPopover || !exp) return;
    const catKey = `explain_cat_${exp.category}`;
    const catLabel = t(catKey) !== catKey ? t(catKey) : exp.category;
    const title = state.uiLang === "tr" ? exp.title_tr : exp.title_en;
    const reason = state.uiLang === "tr" ? exp.reason_tr : exp.reason_en;
    explainPopover.innerHTML = `
      <div class="explain-pop-head">
        <span class="explain-cat-pill">${escapeHtml(catLabel)}</span>
        <span class="meta-chip">L${exp.target_line_start}</span>
      </div>
      <div class="explain-pop-title">${escapeHtml(title)}</div>
      <div class="explain-pop-reason">${escapeHtml(reason)}</div>
    `;
    const top = anchorEl ? Math.max(8, anchorEl.offsetTop - dstHighlight.scrollTop + 22) : 12;
    explainPopover.style.top = `${top}px`;
    explainPopover.classList.remove("hidden");
  }

  if (explainToggle) {
    explainToggle.addEventListener("change", () => {
      state.explainMode = explainToggle.checked;
      applyExplainMarkers();
    });
  }

  dstHighlightCode.addEventListener("click", (e) => {
    if (!state.explainMode) return;
    const lineEl = e.target.closest(".code-line.explain-line");
    if (!lineEl) {
      if (explainPopover) explainPopover.classList.add("hidden");
      return;
    }
    const idx = Number(lineEl.dataset.explainIdx);
    const exp = state.explanations[idx];
    if (exp) showExplainPopover(exp, lineEl);
  });

  function syncLangUI() {
    const isCpp = state.from === "cpp";
    fromBadge.textContent = isCpp ? "C++" : "Rust";
    fromBadge.className = `lang-badge ${state.from}`;
    toBadge.textContent = state.to === "cpp" ? "C++20" : "Rust";
    toBadge.className = `lang-badge ${state.to}`;

    srcDot.className = `dot ${state.from}`;
    dstDot.className = `dot ${state.to}`;
    srcPaneLabel.textContent = t("src_pane", { lang: isCpp ? "C++" : "Rust" });
    dstPaneLabel.textContent = t("dst_pane", { lang: state.to === "cpp" ? "C++20" : "Rust" });
    irLangChip.textContent = t("ir_source", { lang: isCpp ? "C++" : "Rust" });
    updatePolarityAttr();
    renderSource();
  }

  // --- Navigation Tabs (Vertical Command Rail) ---
  function moveNavIndicator(activeTab) {
    if (!activeTab || !navIndicator) return;
    navIndicator.style.height = `${activeTab.offsetHeight}px`;
    navIndicator.style.transform = `translateY(${activeTab.offsetTop}px)`;
  }

  function switchView(target) {
    const tab = Array.from(navTabs).find((el) => el.dataset.view === target);
    if (!tab) return;
    state.activeView = target;
    navTabs.forEach((btn) => {
      btn.classList.toggle("active", btn === tab);
      btn.setAttribute("aria-selected", btn === tab ? "true" : "false");
    });
    moveNavIndicator(tab);
    views.forEach((v) => v.classList.toggle("active", v.id === `view-${target}`));
    updateTopbarBreadcrumb();
    if (target === "ir") {
      runDumpIr();
    } else if (target === "graph") {
      renderDependencyGraph({ animate: true });
    } else if (target === "diff") {
      runDiff();
    }
  }

  navTabs.forEach((tab) => {
    tab.addEventListener("click", () => switchView(tab.dataset.view));
  });
  window.addEventListener("resize", () => {
    moveNavIndicator(document.querySelector(".nav-tab.active"));
  });

  // --- Kinetic Bridge Spine (Drag Resizer + Swap Orb) ---
  if (bridgeSpine && dropZone) {
    let resizing = false;
    bridgeSpine.addEventListener("mousedown", (e) => {
      if (e.target.closest("#spine-swap-btn")) return;
      e.preventDefault();
      resizing = true;
      document.body.style.cursor = "col-resize";
    });
    window.addEventListener("mousemove", (e) => {
      if (!resizing) return;
      const rect = dropZone.getBoundingClientRect();
      if (rect.width <= 0) return;
      const pct = Math.max(25, Math.min(75, ((e.clientX - rect.left) / rect.width) * 100));
      dropZone.style.setProperty("--split-ratio", `${pct.toFixed(1)}%`);
    });
    window.addEventListener("mouseup", () => {
      if (!resizing) return;
      resizing = false;
      document.body.style.cursor = "";
    });
    bridgeSpine.addEventListener("dblclick", (e) => {
      if (e.target.closest("#spine-swap-btn")) return;
      dropZone.style.setProperty("--split-ratio", "50%");
    });
  }

  if (spineSwapBtn) {
    spineSwapBtn.addEventListener("click", () => {
      spineSwapBtn.classList.toggle("rotated");
      if (state.mode === "project") projectSwapBtn.click();
      else swapBtn.click();
    });
  }

  // --- Theme & Settings ---
  const savedTheme = localStorage.getItem("oxide_theme") || "dark";
  document.documentElement.setAttribute("data-theme", savedTheme);
  themeToggle.addEventListener("click", () => {
    const cur = document.documentElement.getAttribute("data-theme");
    const next = cur === "dark" ? "light" : "dark";
    document.documentElement.setAttribute("data-theme", next);
    localStorage.setItem("oxide_theme", next);
  });

  function getTranspileOptions() {
    return {
      cpp_std: state.cppStd,
      naming_style: state.namingStyle,
      auto_format: state.autoFormat,
      strict_safe: state.strictSafe,
      preserve_comments: state.preserveComments,
      cpp_exceptions: state.cppExceptions,
    };
  }

  settingCppStd.value = state.cppStd;
  if (settingNamingStyle) settingNamingStyle.value = state.namingStyle;
  settingAutoFormat.checked = state.autoFormat;
  settingStrictSafe.checked = state.strictSafe;
  settingPreserveComments.checked = state.preserveComments;
  if (settingCppExceptions) {
    settingCppExceptions.checked = state.cppExceptions;
    settingCppExceptions.addEventListener("change", () => {
      state.cppExceptions = settingCppExceptions.checked;
      localStorage.setItem("oxide_cpp_exceptions", String(state.cppExceptions));
      scheduleLiveTranspile();
    });
  }

  function scheduleLiveTranspile() {
    if (state.liveMode) {
      clearTimeout(state.debounceTimer);
      state.debounceTimer = setTimeout(runTranspile, 120);
    }
  }

  settingsToggle.addEventListener("click", (e) => {
    e.stopPropagation();
    settingsDrawer.classList.toggle("hidden");
  });
  closeSettingsBtn.addEventListener("click", () => settingsDrawer.classList.add("hidden"));
  document.addEventListener("click", (e) => {
    if (!settingsDrawer.classList.contains("hidden") && !settingsDrawer.contains(e.target) && !settingsToggle.contains(e.target)) {
      settingsDrawer.classList.add("hidden");
    }
    if (!qualityPopover.classList.contains("hidden") && !qualityPopover.contains(e.target) && e.target !== qualityBadge) {
      qualityPopover.classList.add("hidden");
    }
  });

  settingCppStd.addEventListener("change", () => {
    state.cppStd = settingCppStd.value;
    localStorage.setItem("oxide_cpp_std", state.cppStd);
    runTranspile();
  });
  if (settingNamingStyle) {
    settingNamingStyle.addEventListener("change", () => {
      state.namingStyle = settingNamingStyle.value;
      localStorage.setItem("oxide_naming_style", state.namingStyle);
      runTranspile();
    });
  }
  settingAutoFormat.addEventListener("change", () => {
    state.autoFormat = settingAutoFormat.checked;
    localStorage.setItem("oxide_auto_format", String(state.autoFormat));
    runTranspile();
  });
  settingStrictSafe.addEventListener("change", () => {
    state.strictSafe = settingStrictSafe.checked;
    localStorage.setItem("oxide_strict_safe", String(state.strictSafe));
    runTranspile();
  });
  settingPreserveComments.addEventListener("change", () => {
    state.preserveComments = settingPreserveComments.checked;
    localStorage.setItem("oxide_preserve_comments", String(state.preserveComments));
    runTranspile();
  });

  function openExternalUrl(url) {
    const nativeOpen = window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.openUrl;
    if (nativeOpen) {
      nativeOpen.postMessage({ url });
    } else {
      window.open(url, "_blank", "noopener");
    }
  }

  const SKIPPED_UPDATE_KEY = "oxide_skipped_version";

  function normalizeVersionTag(v) {
    return String(v || "").trim().replace(/^v/i, "");
  }

  function formatInlineMarkdown(escapedText) {
    return escapedText
      .replace(/\[([^\]]+)\]\((https:\/\/[^)\s]+)\)/g, (_, label, url) => {
        return `<a href="${url}" data-ext-url="${url}">${label}</a>`;
      })
      .replace(/`([^`]+)`/g, "<code>$1</code>")
      .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>");
  }

  function renderReleaseNotes(markdown) {
    const raw = String(markdown || "").trim();
    if (!raw) {
      return `<p>${escapeHtml(t("update_notes_empty"))}</p>`;
    }
    const lines = raw.replace(/\r\n/g, "\n").split("\n");
    const html = [];
    let listType = null;

    const closeList = () => {
      if (listType) {
        html.push(listType === "ol" ? "</ol>" : "</ul>");
        listType = null;
      }
    };

    for (const line of lines) {
      const trimmed = line.trim();
      if (!trimmed) {
        closeList();
        continue;
      }
      const headingMatch = trimmed.match(/^(#{1,4})\s+(.+)$/);
      if (headingMatch) {
        closeList();
        const tag = headingMatch[1].length <= 2 ? "h3" : "h4";
        html.push(`<${tag}>${formatInlineMarkdown(escapeHtml(headingMatch[2]))}</${tag}>`);
        continue;
      }
      const ulMatch = trimmed.match(/^[-*+]\s+(.+)$/);
      if (ulMatch) {
        if (listType !== "ul") {
          closeList();
          listType = "ul";
          html.push("<ul>");
        }
        html.push(`<li>${formatInlineMarkdown(escapeHtml(ulMatch[1]))}</li>`);
        continue;
      }
      const olMatch = trimmed.match(/^\d+\.\s+(.+)$/);
      if (olMatch) {
        if (listType !== "ol") {
          closeList();
          listType = "ol";
          html.push("<ol>");
        }
        html.push(`<li>${formatInlineMarkdown(escapeHtml(olMatch[1]))}</li>`);
        continue;
      }
      closeList();
      html.push(`<p>${formatInlineMarkdown(escapeHtml(trimmed))}</p>`);
    }
    closeList();
    return html.join("");
  }

  function refreshUpdateModalText() {
    const info = state.pendingUpdate;
    if (!info) return;
    const latestTag = info.latest.startsWith("v") ? info.latest : `v${info.latest}`;
    const currentTag = info.current.startsWith("v") ? info.current : `v${info.current}`;
    updateVerCurrent.textContent = currentTag;
    updateVerLatest.textContent = latestTag;

    const metaParts = [];
    if (info.asset_size > 0) metaParts.push(formatBytes(info.asset_size));
    if (info.published_at) metaParts.push(info.published_at.slice(0, 10));
    updateMetaChip.textContent = metaParts.join(" · ");
    updateMetaChip.classList.toggle("hidden", metaParts.length === 0);

    updateNotesHeading.textContent = t("update_notes_heading", { version: latestTag });
    updateNotesContent.innerHTML = renderReleaseNotes(info.notes);
    updateNotesContent.querySelectorAll("a[data-ext-url]").forEach((a) => {
      a.addEventListener("click", (ev) => {
        ev.preventDefault();
        openExternalUrl(a.dataset.extUrl);
      });
    });

    if (!state.updateInstalling) {
      if (info.can_direct_install) {
        updateInstallBtn.textContent =
          info.install_mode === "replace_app" ? t("update_btn_install_now") : t("update_btn_install");
      } else {
        updateInstallBtn.textContent = t("update_btn_open_release");
      }
    }
  }

  function setUpdateButtonsDisabled(disabled) {
    updateSkipBtn.disabled = disabled;
    updateLaterBtn.disabled = disabled;
    updateInstallBtn.disabled = disabled;
    updateModalClose.disabled = disabled;
  }

  // --- Native <dialog> Top-Layer & Light-Dismiss Helpers (Modern Web Guidance) ---
  let supportsDisplayTransition;
  function canTransitionDisplay() {
    if (supportsDisplayTransition !== undefined) return supportsDisplayTransition;
    if (!window.CSS?.supports?.("transition-behavior", "allow-discrete") || !document.body) {
      return false;
    }
    const probe = document.createElement("div");
    probe.style.cssText = "transition: display 1s allow-discrete !important; display: block;";
    document.body.appendChild(probe);
    getComputedStyle(probe).display;
    probe.style.display = "none";
    supportsDisplayTransition = getComputedStyle(probe).display === "block";
    probe.remove();
    return supportsDisplayTransition;
  }

  function supportsTopLayerExit() {
    return window.CSS?.supports?.("overlay", "auto") && canTransitionDisplay();
  }

  function openDialogModal(dialogEl) {
    if (!dialogEl) return;
    dialogEl.removeAttribute("data-closing");
    if (typeof dialogEl.showModal === "function") {
      if (!dialogEl.open) dialogEl.showModal();
    } else {
      dialogEl.classList.remove("hidden");
    }
  }

  async function closeTopLayer(dialogEl) {
    if (!dialogEl) return;
    if (typeof dialogEl.close !== "function") {
      dialogEl.classList.add("hidden");
      return;
    }
    if (!dialogEl.open) return;
    if (!supportsTopLayerExit()) {
      dialogEl.setAttribute("data-closing", "");
      const animations = dialogEl.getAnimations({ subtree: true });
      if (animations.length > 0) {
        await Promise.race([
          Promise.allSettled(animations.map((a) => a.finished)),
          new Promise((r) => setTimeout(r, 300)),
        ]);
      }
      if (!dialogEl.hasAttribute("data-closing")) return;
      dialogEl.removeAttribute("data-closing");
    }
    dialogEl.close();
  }

  function bindDialogLightDismiss(dialogEl, onClose, canClose = () => true) {
    if (!dialogEl) return;
    dialogEl.addEventListener("cancel", (event) => {
      event.preventDefault();
      if (canClose()) onClose();
    });
    if (!("closedBy" in HTMLDialogElement.prototype)) {
      dialogEl.addEventListener("click", (event) => {
        if (event.target !== dialogEl) return;
        const rect = dialogEl.getBoundingClientRect();
        const inside =
          rect.top <= event.clientY &&
          event.clientY <= rect.top + rect.height &&
          rect.left <= event.clientX &&
          event.clientX <= rect.left + rect.width;
        if (!inside && canClose()) onClose();
      });
    }
  }

  function openUpdateModal(info) {
    state.pendingUpdate = info;
    state.updateInstalling = false;
    if (state.updatePollTimer) {
      clearInterval(state.updatePollTimer);
      state.updatePollTimer = null;
    }
    updateProgressWrap.classList.add("hidden");
    updateProgressBar.style.width = "0%";
    updateProgressBar.classList.remove("indeterminate");
    updateErrorBox.classList.add("hidden");
    updateErrorBox.textContent = "";
    setUpdateButtonsDisabled(false);
    refreshUpdateModalText();
    openDialogModal(updateModalBackdrop);
  }

  function closeUpdateModal() {
    if (state.updateInstalling) return;
    if (state.updatePollTimer) {
      clearInterval(state.updatePollTimer);
      state.updatePollTimer = null;
    }
    closeTopLayer(updateModalBackdrop);
  }

  function requestNativeQuit() {
    const nativeQuit = window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.quitApp;
    if (nativeQuit) {
      nativeQuit.postMessage({});
      return;
    }
    try {
      window.close();
    } catch (_) {}
  }

  function updateProgressUI(status) {
    const st = status.state || "idle";
    const pct = Math.max(0, Math.min(100, Number(status.progress || 0)));
    updateProgressWrap.classList.remove("hidden");

    if (st === "downloading") {
      const hasTotal = Number(status.total_bytes || 0) > 0;
      updateProgressBar.classList.toggle("indeterminate", !hasTotal);
      updateProgressBar.style.width = hasTotal ? `${pct}%` : "42%";
      updateProgressPct.textContent = hasTotal
        ? `${pct}% (${formatBytes(status.downloaded_bytes)} / ${formatBytes(status.total_bytes)})`
        : formatBytes(status.downloaded_bytes || 0);
      updateProgressLabel.textContent = t("update_stage_downloading");
    } else if (st === "extracting") {
      updateProgressBar.classList.remove("indeterminate");
      updateProgressBar.style.width = `${Math.max(92, pct)}%`;
      updateProgressPct.textContent = `${Math.max(92, pct)}%`;
      updateProgressLabel.textContent = t("update_stage_extracting");
    } else if (st === "installing") {
      updateProgressBar.classList.remove("indeterminate");
      updateProgressBar.style.width = `${Math.max(96, pct)}%`;
      updateProgressPct.textContent = `${Math.max(96, pct)}%`;
      updateProgressLabel.textContent = t("update_stage_installing");
    } else if (st === "restarting") {
      updateProgressBar.classList.remove("indeterminate");
      updateProgressBar.style.width = "100%";
      updateProgressPct.textContent = "100%";
      updateProgressLabel.textContent = t("update_stage_restarting");
    } else if (st === "opened_installer") {
      updateProgressBar.classList.remove("indeterminate");
      updateProgressBar.style.width = "100%";
      updateProgressPct.textContent = "100%";
      updateProgressLabel.textContent = t("update_stage_opened_installer");
    }
  }

  async function startUpdateInstall() {
    const info = state.pendingUpdate;
    if (!info || state.updateInstalling) return;
    if (!info.can_direct_install || !info.download_url || !info.asset_name) {
      openExternalUrl(info.url);
      return;
    }

    state.updateInstalling = true;
    setUpdateButtonsDisabled(true);
    updateErrorBox.classList.add("hidden");
    updateProgressWrap.classList.remove("hidden");
    updateProgressBar.classList.add("indeterminate");
    updateProgressPct.textContent = "0%";
    updateProgressLabel.textContent = t("update_stage_starting");

    try {
      const startRes = await apiPost("/api/install-update", {
        download_url: info.download_url,
        asset_name: info.asset_name,
        version: info.latest,
        asset_size: info.asset_size || 0,
      });
      if (!startRes.ok) {
        throw new Error(startRes.error || "Failed to start update");
      }
      updateProgressUI(startRes);

      if (state.updatePollTimer) clearInterval(state.updatePollTimer);
      state.updatePollTimer = setInterval(async () => {
        try {
          const res = await fetch("/api/update-status");
          const st = await res.json();
          if (!st || !st.ok) return;
          updateProgressUI(st);
          if (st.state === "restarting") {
            clearInterval(state.updatePollTimer);
            state.updatePollTimer = null;
            localStorage.removeItem(SKIPPED_UPDATE_KEY);
            setTimeout(requestNativeQuit, 350);
          } else if (st.state === "opened_installer") {
            clearInterval(state.updatePollTimer);
            state.updatePollTimer = null;
            state.updateInstalling = false;
            updateModalClose.disabled = false;
            updateLaterBtn.disabled = false;
          } else if (st.state === "error") {
            clearInterval(state.updatePollTimer);
            state.updatePollTimer = null;
            state.updateInstalling = false;
            updateProgressWrap.classList.add("hidden");
            updateErrorBox.textContent = t("update_install_err", { err: st.error || "unknown" });
            updateErrorBox.classList.remove("hidden");
            setUpdateButtonsDisabled(false);
            updateInstallBtn.textContent = t("update_btn_retry");
          }
        } catch (_) {}
      }, 250);
    } catch (e) {
      state.updateInstalling = false;
      updateProgressWrap.classList.add("hidden");
      updateErrorBox.textContent = t("update_install_err", { err: e.message || String(e) });
      updateErrorBox.classList.remove("hidden");
      setUpdateButtonsDisabled(false);
      updateInstallBtn.textContent = t("update_btn_retry");
    }
  }

  async function checkForUpdates({ silent = false } = {}) {
    if (typeof navigator !== "undefined" && navigator.onLine === false) {
      if (!silent) {
        updateStatus.classList.remove("hidden");
        updateStatus.textContent = t("update_offline");
      }
      return;
    }

    if (!silent) {
      updateStatus.classList.remove("hidden");
      updateStatus.textContent = t("update_checking");
    }

    try {
      const res = await fetch("/api/check-update");
      const data = await res.json();
      if (!data.ok) {
        if (!silent) {
          updateStatus.textContent = data.offline
            ? t("update_offline")
            : t("update_err", { err: data.error || "network" });
        }
        return;
      }

      if (data.update_available) {
        const skipped = localStorage.getItem(SKIPPED_UPDATE_KEY);
        const latestNorm = normalizeVersionTag(data.latest);
        if (!silent) {
          updateStatus.innerHTML = "";
          const msg = document.createElement("div");
          msg.textContent = t("update_avail", { latest: data.latest, current: data.current });
          const btn = document.createElement("button");
          btn.className = "update-link-btn";
          btn.textContent = t("update_btn_install");
          btn.addEventListener("click", () => {
            settingsDrawer.classList.add("hidden");
            openUpdateModal(data);
          });
          updateStatus.appendChild(msg);
          updateStatus.appendChild(btn);
        }
        if (!silent || skipped !== latestNorm) {
          settingsDrawer.classList.add("hidden");
          openUpdateModal(data);
        }
      } else if (!silent) {
        updateStatus.textContent = t("update_latest", { version: data.current });
      }
    } catch (e) {
      if (!silent) {
        updateStatus.textContent = t("update_err", { err: String(e) });
      }
    }
  }

  updateModalClose.addEventListener("click", closeUpdateModal);
  updateLaterBtn.addEventListener("click", closeUpdateModal);
  updateSkipBtn.addEventListener("click", () => {
    if (state.updateInstalling || !state.pendingUpdate) return;
    const norm = normalizeVersionTag(state.pendingUpdate.latest);
    localStorage.setItem(SKIPPED_UPDATE_KEY, norm);
    const verLabel = state.pendingUpdate.latest;
    closeUpdateModal();
    toast(t("update_skipped_toast", { version: verLabel }));
  });
  updateInstallBtn.addEventListener("click", startUpdateInstall);
  updateGithubLink.addEventListener("click", () => {
    if (state.pendingUpdate && state.pendingUpdate.url) {
      openExternalUrl(state.pendingUpdate.url);
    }
  });
  bindDialogLightDismiss(updateModalBackdrop, closeUpdateModal, () => !state.updateInstalling);

  checkUpdateBtn.addEventListener("click", () => {
    checkForUpdates({ silent: false });
  });

  // --- Quality Badge, Benchmarks & Error Jump ---
  function renderQualityBadge(q) {
    state.lastQuality = q || null;
    if (!q) {
      qualityBadge.classList.add("hidden");
      qualityPopover.classList.add("hidden");
      return;
    }
    qualityBadge.classList.remove("hidden", "warn", "low");
    if (q.score < 65) qualityBadge.classList.add("low");
    else if (q.score < 85) qualityBadge.classList.add("warn");

    const label = q.kind === "safety" ? t("quality_safety") : t("quality_modernity");
    qualityBadge.textContent = `${label} ${q.grade} · ${q.score}/100`;

    qualityPopover.innerHTML = "";
    const titleEl = document.createElement("div");
    titleEl.className = "quality-popover-title";
    titleEl.textContent = `${label} ${q.grade} (${q.score}/100)`;
    const subEl = document.createElement("div");
    subEl.className = "quality-popover-sub";
    subEl.textContent = q.summary || "";
    qualityPopover.appendChild(titleEl);
    qualityPopover.appendChild(subEl);

    if (q.warnings && q.warnings.length > 0) {
      const list = document.createElement("div");
      list.className = "quality-warn-list";
      for (const w of q.warnings) {
        const row = document.createElement("div");
        renderErrorWithJumpLinks(row, w);
        list.appendChild(row);
      }
      qualityPopover.appendChild(list);
    }

    if (q.quick_fixes && q.quick_fixes.length > 0 && state.mode === "single") {
      const qfTitle = document.createElement("div");
      qfTitle.className = "quality-qf-title";
      qfTitle.textContent = t("quick_fixes_heading");
      qualityPopover.appendChild(qfTitle);

      const qfList = document.createElement("div");
      qfList.className = "quality-qf-list";
      for (const qf of q.quick_fixes) {
        const card = document.createElement("div");
        card.className = "quality-qf-item";
        const msg = state.uiLang === "tr" ? qf.message_tr : qf.message_en;
        const info = document.createElement("div");
        info.className = "quality-qf-msg";
        info.textContent = `L${qf.line} [${qf.rule_id}]: ${msg}`;
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "btn-mini btn-accent";
        btn.textContent = t("apply_fix_btn");
        btn.addEventListener("click", async () => {
          btn.disabled = true;
          try {
            const res = await apiPost("/api/apply-fix", {
              code: state.lastResultCode,
              line: qf.line,
              original_snippet: qf.original_snippet,
              suggested_fix: qf.suggested_fix,
              lang: state.to,
              strict_safe: state.strictSafe,
            });
            if (res.ok) {
              renderTarget(res.code);
              if (res.quality) renderQualityBadge(res.quality);
              toast(t("fix_applied_toast"));
            } else {
              toast(res.error || t("status_err"), "err");
              btn.disabled = false;
            }
          } catch (_) {
            btn.disabled = false;
          }
        });
        card.appendChild(info);
        card.appendChild(btn);
        qfList.appendChild(card);
      }
      qualityPopover.appendChild(qfList);
    }
  }

  qualityBadge.addEventListener("click", (e) => {
    e.stopPropagation();
    if (!qualityPopover.innerHTML) return;
    qualityPopover.classList.toggle("hidden");
  });

  function formatBytes(bytes) {
    if (!bytes) return "—";
    if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
    return `${(bytes / 1024).toFixed(1)} KB`;
  }

  function formatRuntimeUs(us) {
    if (!us) return "0 µs";
    if (us >= 1000) return `${(us / 1000).toFixed(2)} ms`;
    return `${us} µs`;
  }

  function renderBenchmarks(v) {
    if (!v || !v.success) {
      benchmarkGrid.classList.add("hidden");
      benchmarkGrid.innerHTML = "";
      return;
    }
    const cards = [
      {
        title: t("bench_compile"),
        a: v.orig_compile_ms || 0,
        b: v.target_compile_ms || 0,
        aTxt: `${v.orig_compile_ms || 0} ms`,
        bTxt: `${v.target_compile_ms || 0} ms`,
      },
      {
        title: t("bench_runtime"),
        a: v.orig_run_us || 0,
        b: v.target_run_us || 0,
        aTxt: formatRuntimeUs(v.orig_run_us || 0),
        bTxt: formatRuntimeUs(v.target_run_us || 0),
      },
      {
        title: t("bench_size"),
        a: v.orig_bin_bytes || 0,
        b: v.target_bin_bytes || 0,
        aTxt: formatBytes(v.orig_bin_bytes || 0),
        bTxt: formatBytes(v.target_bin_bytes || 0),
      },
    ];
    benchmarkGrid.innerHTML = "";
    for (const c of cards) {
      const max = Math.max(c.a, c.b, 1);
      const aPct = Math.max(8, Math.round((c.a / max) * 100));
      const bPct = Math.max(8, Math.round((c.b / max) * 100));
      const card = document.createElement("div");
      card.className = "bench-card";
      card.innerHTML = `
        <div class="bench-title">${escapeHtml(c.title)}</div>
        <div class="bench-vals"><span>Orig: ${escapeHtml(c.aTxt)}</span><span>Target: ${escapeHtml(c.bTxt)}</span></div>
        <div class="bench-bar-track">
          <div class="bench-bar orig" style="width:${aPct / 2}%"></div>
          <div class="bench-bar target" style="width:${bPct / 2}%"></div>
        </div>
      `;
      benchmarkGrid.appendChild(card);
    }
    benchmarkGrid.classList.remove("hidden");
  }

  function jumpToEditorLine(line, col = 1, filename = null) {
    if (state.mode === "project" && filename) {
      const cleanName = filename.split(/[\\/]/).pop();
      const match = state.projectFiles.find(
        (f) => f.path === filename || f.path.endsWith(`/${cleanName}`) || f.path === cleanName
      );
      if (match && match.path !== state.activeInputPath) {
        selectInputFile(match.path);
      }
    }
    const lines = srcEditor.value.split("\n");
    const targetLine = Math.max(1, Math.min(line, lines.length));
    let offset = 0;
    for (let i = 0; i < targetLine - 1; i++) {
      offset += lines[i].length + 1;
    }
    const lineLen = lines[targetLine - 1]?.length || 0;
    const start = offset + Math.max(0, Math.min(col - 1, lineLen));
    const end = offset + lineLen;
    srcEditor.focus();
    srcEditor.setSelectionRange(start, end);
    const lineHeight = 21;
    srcEditor.scrollTop = Math.max(0, (targetLine - 4) * lineHeight);
    syncSourceScroll();
  }

  function renderErrorWithJumpLinks(container, text) {
    container.innerHTML = "";
    const str = String(text || "");
    const locRe = /(?:([A-Za-z0-9_./\\-]+\.(?:cpp|cc|cxx|h|hpp|rs)):(\d+)(?::(\d+))?|\((\d+):(\d+)\)|\bline\s+(\d+)\b)/g;
    let lastIdx = 0;
    let m;
    while ((m = locRe.exec(str)) !== null) {
      if (m.index > lastIdx) {
        container.appendChild(document.createTextNode(str.slice(lastIdx, m.index)));
      }
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "err-loc-link";
      btn.textContent = m[0];
      const fname = m[1] || null;
      const line = parseInt(m[2] || m[4] || m[6] || "1", 10);
      const col = parseInt(m[3] || m[5] || "1", 10);
      btn.addEventListener("click", (ev) => {
        ev.stopPropagation();
        jumpToEditorLine(line, col, fname);
      });
      container.appendChild(btn);
      lastIdx = locRe.lastIndex;
    }
    if (lastIdx < str.length) {
      container.appendChild(document.createTextNode(str.slice(lastIdx)));
    }
  }

  // --- API Calls ---
  async function apiPost(url, payload, signal) {
    const res = await fetch(url, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
      signal,
    });
    return await res.json();
  }

  async function runTranspile() {
    if (state.mode === "project") {
      return runProjectTranspile();
    }
    const code = srcEditor.value;
    if (!code.trim()) {
      renderTarget("");
      renderQualityBadge(null);
      transpileStatus.textContent = t("status_ready");
      transpileStatus.classList.remove("err", "clickable");
      return;
    }
    if (state.abortCtrl) state.abortCtrl.abort();
    state.abortCtrl = new AbortController();

    try {
      const data = await apiPost(
        "/api/transpile",
        { code, from: state.from, to: state.to, ...getTranspileOptions() },
        state.abortCtrl.signal
      );
      if (data.ok) {
        state.sourceMap = data.source_map || [];
        state.irNodes = data.ir_nodes || [];
        state.explanations = data.explanations || [];
        renderTarget(data.code);
        renderQualityBadge(data.quality);
        statParse.textContent = `${data.stats.parse_us} µs`;
        statPass.textContent = `${data.stats.pass_us} µs`;
        statCodegen.textContent = `${data.stats.codegen_us} µs`;
        statTotal.textContent = `${data.stats.total_us} µs`;
        statItems.textContent = `${data.stats.ir_items}`;
        updateSparkBar(data.stats.parse_us, data.stats.pass_us, data.stats.codegen_us);
        transpileStatus.textContent = t("status_ok");
        transpileStatus.classList.remove("err", "clickable");
        triggerBridgePulse();
      } else {
        renderQualityBadge(null);
        renderErrorWithJumpLinks(transpileStatus, data.error || t("status_err"));
        transpileStatus.classList.add("err");
      }
    } catch (e) {
      if (e.name !== "AbortError") {
        transpileStatus.textContent = t("status_conn_err");
        transpileStatus.classList.add("err");
      }
    }
  }

  async function runVerify() {
    if (state.mode === "project") {
      return runProjectVerify();
    }
    const code = srcEditor.value;
    if (!code.trim()) {
      toast(t("verify_enter_code"), "err");
      return;
    }
    verifyDrawer.classList.remove("hidden");
    verifyProgress.classList.add("loading");
    verifyStatusPill.className = "status-pill";
    verifyStatusPill.textContent = t("verify_compiling");
    verifyTimes.textContent = "";
    benchmarkGrid.classList.add("hidden");
    stdoutGrid.classList.add("hidden");
    verifyErrorBox.classList.add("hidden");
    verifyBtn.disabled = true;

    const verifyFuzzEl = document.getElementById("verify-fuzz-bounds");
    const verifySanEl = document.getElementById("verify-sanitizers");
    const verifyAutoHealEl = document.getElementById("verify-auto-heal");
    const verifyInputsEl = document.getElementById("verify-inputs");
    const verifyHealBox = document.getElementById("verify-heal-box");
    const verifySanBox = document.getElementById("verify-sanitizer-box");
    const verifyCasesBox = document.getElementById("verify-cases-box");
    if (verifyHealBox) { verifyHealBox.classList.add("hidden"); verifyHealBox.textContent = ""; }
    if (verifySanBox) { verifySanBox.classList.add("hidden"); verifySanBox.textContent = ""; }
    if (verifyCasesBox) { verifyCasesBox.classList.add("hidden"); verifyCasesBox.textContent = ""; }

    const rawInputs = verifyInputsEl && verifyInputsEl.value.trim()
      ? verifyInputsEl.value.split("|").map((s) => s.trim())
      : [];

    try {
      const data = await apiPost("/api/verify", {
        code,
        from: state.from,
        to: state.to,
        fuzz_bounds: Boolean(verifyFuzzEl && verifyFuzzEl.checked),
        sanitizers: Boolean(verifySanEl && verifySanEl.checked),
        auto_heal: Boolean(verifyAutoHealEl && verifyAutoHealEl.checked),
        inputs: rawInputs,
        ...getTranspileOptions(),
      });
      verifyProgress.classList.remove("loading");
      verifyBtn.disabled = false;

      if (!data.ok) {
        verifyStatusPill.className = "status-pill fail";
        verifyStatusPill.textContent = t("verify_err_pill");
        renderErrorWithJumpLinks(verifyErrorBox, data.error || t("verify_unknown_err"));
        verifyErrorBox.classList.remove("hidden");
        return;
      }

      renderTarget(data.transpiled_code);
      if (data.quality) renderQualityBadge(data.quality);
      if (verifyHealBox && data.heal_actions && data.heal_actions.length > 0) {
        const header = t("heal_applied_heading", {
          count: data.heal_actions.length,
          attempts: data.heal_attempts || 1,
        });
        const lines = data.heal_actions.map((a) => {
          const desc = state.uiLang === "tr" ? a.description_tr : a.description_en;
          const loc = a.line ? `L${a.line}` : "";
          return `• [${a.rule_id}${loc ? " " + loc : ""}] ${desc}`;
        });
        verifyHealBox.textContent = `${header}\n${lines.join("\n")}`;
        verifyHealBox.classList.remove("hidden");
      }
      const v = data.verify;
      verifyTimes.textContent = t("verify_times_single", {
        orig: v.orig_compile_ms,
        target: v.target_compile_ms,
      });
      renderBenchmarks(v);
      if (verifySanBox && v.sanitizer_report) {
        const sr = v.sanitizer_report;
        verifySanBox.textContent = `C++ Sanitizer: ${sr.cpp_sanitizer_message}\nRust Miri: ${sr.miri_message}`;
        verifySanBox.classList.remove("hidden");
      }
      if (verifyCasesBox && v.case_results && v.case_results.length > 0) {
        verifyCasesBox.textContent = v.case_results
          .map((c) => `[${c.passed ? "PASS" : "FAIL"}] ${c.label} (exit ${c.orig_exit}/${c.target_exit})`)
          .join("\n");
        verifyCasesBox.classList.remove("hidden");
      }
      if (v.success) {
        verifyStatusPill.className = "status-pill pass";
        verifyStatusPill.textContent = t("verify_pass_pill");
        origStdout.textContent = v.orig_stdout || t("verify_empty_out");
        targetStdout.textContent = v.target_stdout || t("verify_empty_out");
        stdoutGrid.classList.remove("hidden");
        toast(t("verify_pass_toast"));
      } else {
        verifyStatusPill.className = "status-pill fail";
        verifyStatusPill.textContent = t("verify_fail_pill");
        renderErrorWithJumpLinks(verifyErrorBox, v.error || t("verify_mismatch"));
        verifyErrorBox.classList.remove("hidden");
      }
    } catch (e) {
      verifyProgress.classList.remove("loading");
      verifyBtn.disabled = false;
      verifyStatusPill.className = "status-pill fail";
      verifyStatusPill.textContent = t("verify_conn_pill");
      verifyErrorBox.textContent = String(e);
      verifyErrorBox.classList.remove("hidden");
    }
  }

  function renderInteractiveIr(irText, nodes) {
    if (!nodes || nodes.length === 0) {
      irOutput.textContent = irText;
      return;
    }
    irOutput.innerHTML = "";
    const hdr = document.createElement("div");
    hdr.className = "ir-node-row ir-header";
    hdr.textContent = (irText || "").split("\n")[0] || "Program";
    irOutput.appendChild(hdr);
    for (const n of nodes) {
      const row = document.createElement("div");
      row.className = `ir-node-row${state.activeIrId === n.ir_id ? " map-active" : ""}`;
      row.dataset.irId = n.ir_id;
      row.style.paddingLeft = `${(n.indent || 1) * 16}px`;
      row.textContent = n.label;
      row.addEventListener("click", () => {
        const match = (state.sourceMap || []).find((m) => m.ir_id === n.ir_id);
        if (match) {
          applySourceMapHighlight(
            [match.src_start_line, match.src_end_line],
            [match.dst_start_line, match.dst_end_line],
            n.ir_id
          );
        }
      });
      irOutput.appendChild(row);
    }
  }

  async function runDumpIr() {
    if (state.mode === "project") {
      if (state.projectFiles.length === 0) {
        irOutput.textContent = t("ir_empty");
        return;
      }
      try {
        const data = await apiPost("/api/dump-ir", {
          files: state.projectFiles,
          active_path: state.activeInputPath,
          from: state.projectFrom,
        });
        irOutput.textContent = data.ok ? data.ir : `${t("ir_err")}: ${data.error}`;
      } catch (e) {
        irOutput.textContent = `${t("ir_conn_err")}: ${e}`;
      }
      return;
    }
    const code = srcEditor.value;
    if (!code.trim()) {
      irOutput.textContent = t("ir_empty");
      return;
    }
    try {
      const data = await apiPost("/api/dump-ir", { code, from: state.from });
      if (data.ok) {
        if (data.ir_nodes) state.irNodes = data.ir_nodes;
        renderInteractiveIr(data.ir, data.ir_nodes);
      } else {
        irOutput.textContent = `${t("ir_err")}: ${data.error}`;
      }
    } catch (e) {
      irOutput.textContent = `${t("ir_conn_err")}: ${e}`;
    }
  }

  async function loadExamples() {
    try {
      const res = await fetch("/api/examples");
      const data = await res.json();
      if (!data.ok) return;
      state.examples = data.examples || [];
      state.exampleCategories = data.categories || [];
      renderBenchExplorer();

      const cppGroup = document.createElement("optgroup");
      cppGroup.dataset.group = "cpp";
      cppGroup.label = t("cpp_examples_group");
      const rsGroup = document.createElement("optgroup");
      rsGroup.dataset.group = "rust";
      rsGroup.label = t("rs_examples_group");

      for (const ex of state.examples) {
        const opt = document.createElement("option");
        opt.value = ex.path;
        opt.textContent = `${ex.name} (${ex.from.toUpperCase()} → ${ex.to.toUpperCase()})`;
        if (ex.from === "cpp") cppGroup.appendChild(opt);
        else rsGroup.appendChild(opt);
      }
      exampleSelect.appendChild(cppGroup);
      exampleSelect.appendChild(rsGroup);

      if (state.examples.length > 0) {
        await loadExampleByPath(state.examples[0].path);
      }
    } catch (_) {}
  }

  async function loadExampleByPath(path) {
    if (!path) return;
    try {
      const res = await fetch(`/api/example?path=${encodeURIComponent(path)}`);
      const data = await res.json();
      if (!data.ok) {
        toast(data.error || t("ex_load_fail"), "err");
        return;
      }
      if (state.mode === "project") {
        state.mode = "single";
        modeSingleBtn.classList.add("active");
        modeProjectBtn.classList.remove("active");
        singleControls.classList.remove("hidden");
        projectControls.classList.add("hidden");
        fileSidebar.classList.add("hidden");
        outputTabs.classList.add("hidden");
        downloadZipBtn.classList.add("hidden");
      }
      state.from = data.from;
      state.to = data.to;
      state.singleFrom = data.from;
      state.singleTo = data.to;
      state.singleCode = data.code;
      srcEditor.value = data.code;
      exampleSelect.value = path;
      syncLangUI();
      verifyDrawer.classList.add("hidden");
      await runTranspile();
    } catch (e) {
      toast(t("ex_load_err"), "err");
    }
  }

  function syncSourceScroll() {
    srcHighlight.scrollTop = srcEditor.scrollTop;
    srcHighlight.scrollLeft = srcEditor.scrollLeft;
    srcGutter.scrollTop = srcEditor.scrollTop;
  }

  // --- Editor Events ---
  srcEditor.addEventListener("input", () => {
    if (state.mode === "project" && state.activeInputPath) {
      const active = state.projectFiles.find((f) => f.path === state.activeInputPath);
      if (active) active.content = srcEditor.value;
    } else if (state.mode === "single") {
      state.singleCode = srcEditor.value;
    }
    renderSource();
    syncSourceScroll();
    scheduleLiveTranspile();
  });

  srcEditor.addEventListener("scroll", syncSourceScroll);

  dstHighlight.addEventListener("scroll", () => {
    dstGutter.scrollTop = dstHighlight.scrollTop;
  });

  srcEditor.addEventListener("keydown", (e) => {
    if (e.key === "Tab") {
      e.preventDefault();
      const start = srcEditor.selectionStart;
      const end = srcEditor.selectionEnd;
      srcEditor.value = srcEditor.value.slice(0, start) + "    " + srcEditor.value.slice(end);
      srcEditor.selectionStart = srcEditor.selectionEnd = start + 4;
      srcEditor.dispatchEvent(new Event("input"));
    }
  });

  // Buttons & Controls
  swapBtn.addEventListener("click", () => {
    swapBtn.classList.toggle("rotated");
    const tmp = state.from;
    state.from = state.to;
    state.to = tmp;
    if (state.lastResultCode.trim()) {
      srcEditor.value = state.lastResultCode;
    }
    if (state.mode === "single") {
      state.singleFrom = state.from;
      state.singleTo = state.to;
      state.singleCode = srcEditor.value;
    }
    syncLangUI();
    runTranspile();
  });

  liveToggle.addEventListener("change", () => {
    state.liveMode = liveToggle.checked;
    if (state.liveMode) runTranspile();
  });

  exampleSelect.addEventListener("change", () => {
    if (exampleSelect.value) loadExampleByPath(exampleSelect.value);
  });

  fileUpload.addEventListener("change", async (e) => {
    const file = e.target.files[0];
    if (!file) return;
    await loadLocalFile(file);
    fileUpload.value = "";
  });

  async function loadLocalFile(file) {
    const text = await file.text();
    const ext = file.name.split(".").pop().toLowerCase();
    if (state.mode === "project") {
      state.mode = "single";
      modeSingleBtn.classList.add("active");
      modeProjectBtn.classList.remove("active");
      singleControls.classList.remove("hidden");
      projectControls.classList.add("hidden");
      fileSidebar.classList.add("hidden");
      outputTabs.classList.add("hidden");
      downloadZipBtn.classList.add("hidden");
    }
    if (ext === "rs") {
      state.from = "rust";
      state.to = "cpp";
    } else if (["cpp", "cc", "cxx", "hpp", "h"].includes(ext)) {
      state.from = "cpp";
      state.to = "rust";
    }
    state.singleFrom = state.from;
    state.singleTo = state.to;
    state.singleCode = text;
    srcEditor.value = text;
    syncLangUI();
    runTranspile();
    toast(t("file_loaded", { name: file.name }));
  }

  // Drag & Drop (supports single file, multi-file, and directories)
  function isSupportedCppPath(name) {
    const ext = name.split(".").pop().toLowerCase();
    return ["h", "hpp", "hh", "hxx", "cpp", "cc", "cxx", "c", "rs"].includes(ext);
  }

  async function readEntryFiles(entry, prefix = "") {
    if (entry.isFile) {
      return new Promise((resolve) => {
        entry.file((file) => {
          const path = prefix ? `${prefix}/${file.name}` : file.name;
          if (!isSupportedCppPath(path)) return resolve([]);
          file.text().then((content) => resolve([{ path, content }])).catch(() => resolve([]));
        }, () => resolve([]));
      });
    }
    if (entry.isDirectory) {
      const reader = entry.createReader();
      const allEntries = [];
      const readBatch = () =>
        new Promise((resolve) => {
          reader.readEntries((batch) => {
            if (!batch || batch.length === 0) resolve();
            else {
              allEntries.push(...batch);
              readBatch().then(resolve);
            }
          }, () => resolve());
        });
      await readBatch();
      const nextPrefix = prefix ? `${prefix}/${entry.name}` : entry.name;
      const nested = await Promise.all(allEntries.map((e) => readEntryFiles(e, nextPrefix)));
      return nested.flat();
    }
    return [];
  }

  dropZone.addEventListener("dragover", (e) => {
    e.preventDefault();
    dropZone.classList.add("drag-over");
  });
  dropZone.addEventListener("dragleave", () => dropZone.classList.remove("drag-over"));
  dropZone.addEventListener("drop", async (e) => {
    e.preventDefault();
    dropZone.classList.remove("drag-over");

    const items = e.dataTransfer.items ? Array.from(e.dataTransfer.items) : [];
    const entries = items
      .map((it) => (it.webkitGetAsEntry ? it.webkitGetAsEntry() : null))
      .filter(Boolean);

    const hasDir = entries.some((en) => en.isDirectory);
    if (hasDir || entries.length > 1 || state.mode === "project") {
      const collected = (await Promise.all(entries.map((en) => readEntryFiles(en)))).flat();
      if (collected.length > 0) {
        const dirName = entries.find((en) => en.isDirectory)?.name || "cpp_project";
        loadProjectFiles(collected, dirName);
        return;
      }
    }

    if (e.dataTransfer.files.length > 1) {
      const files = Array.from(e.dataTransfer.files).filter((f) => isSupportedCppPath(f.name));
      if (files.length > 0) {
        const loaded = await Promise.all(
          files.map(async (f) => ({ path: f.webkitRelativePath || f.name, content: await f.text() }))
        );
        loadProjectFiles(loaded, "cpp_project");
        return;
      }
    }

    if (e.dataTransfer.files.length === 1) {
      await loadLocalFile(e.dataTransfer.files[0]);
    }
  });

  transpileBtn.addEventListener("click", runTranspile);
  verifyBtn.addEventListener("click", runVerify);
  closeVerifyBtn.addEventListener("click", () => verifyDrawer.classList.add("hidden"));
  clearBtn.addEventListener("click", () => {
    if (state.mode === "project") {
      state.projectFiles = [];
      state.activeInputPath = null;
      state.projectOutputFiles = [];
      state.activeOutputPath = null;
      state.projectAnalysis = null;
      srcEditor.value = "";
      renderProjectFileList();
      renderProjectOutputTabs();
      renderProjectAnalysis();
      renderSource();
      renderTarget("");
      verifyDrawer.classList.add("hidden");
      return;
    }
    srcEditor.value = "";
    renderSource();
    renderTarget("");
    verifyDrawer.classList.add("hidden");
  });

  async function copyTextSafe(text) {
    const nativeCopy = window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.copyText;
    if (nativeCopy) {
      nativeCopy.postMessage({ text });
      return;
    }
    await navigator.clipboard.writeText(text);
  }

  formatBtn.addEventListener("click", async () => {
    if (!state.lastResultCode) return;
    try {
      const data = await apiPost("/api/format", {
        code: state.lastResultCode,
        lang: state.to,
      });
      if (data.ok && data.formatted) {
        renderTarget(data.code);
        if (state.mode === "project" && state.activeOutputPath) {
          const outF = state.projectOutputFiles.find((f) => f.path === state.activeOutputPath);
          if (outF) outF.content = data.code;
        }
        toast(t("fmt_ok", { tool: data.tool }));
      } else {
        toast(t("fmt_unavailable", { msg: data.message || "not installed" }), "err");
      }
    } catch (_) {
      toast(t("fmt_unavailable", { msg: "connection" }), "err");
    }
  });

  copyBtn.addEventListener("click", async () => {
    if (!state.lastResultCode) return;
    await copyTextSafe(state.lastResultCode);
    copyBtn.classList.add("copied");
    copyBtn.textContent = t("btn_copied");
    setTimeout(() => {
      copyBtn.classList.remove("copied");
      copyBtn.textContent = t("btn_copy");
    }, 1300);
    toast(t("copied_code"));
  });

  downloadBtn.addEventListener("click", () => {
    if (!state.lastResultCode) return;
    const ext = state.to === "cpp" ? "cpp" : "rs";
    let filename = `oxide_output.${ext}`;
    if (state.mode === "project" && state.activeOutputPath) {
      filename = state.activeOutputPath.split("/").pop() || filename;
    }
    const nativeSave = window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.saveFile;
    if (nativeSave) {
      nativeSave.postMessage({ filename, content: state.lastResultCode });
      return;
    }
    const blob = new Blob([state.lastResultCode], { type: "text/plain;charset=utf-8" });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = filename;
    a.click();
    URL.revokeObjectURL(a.href);
  });

  refreshIrBtn.addEventListener("click", runDumpIr);
  copyIrBtn.addEventListener("click", async () => {
    await copyTextSafe(irOutput.textContent);
    toast(t("copied_ir"));
  });

  // --- Native / Server Folder Picker ---
  let nextPickReqId = 1;
  const pendingFolderPicks = new Map();
  window.__oxideResolveFolderPick = (id, path) => {
    const resolve = pendingFolderPicks.get(id);
    if (resolve) {
      pendingFolderPicks.delete(id);
      resolve(path || null);
    }
  };

  async function pickFolderNativeOrApi(title, initialDir = "") {
    const nativePick =
      window.webkit &&
      window.webkit.messageHandlers &&
      window.webkit.messageHandlers.pickFolder;
    if (nativePick) {
      const path = await new Promise((resolve) => {
        const id = nextPickReqId++;
        pendingFolderPicks.set(id, resolve);
        nativePick.postMessage({ id, title, initialDir });
      });
      return path ? { ok: true, cancelled: false, path } : { ok: true, cancelled: true };
    }
    return await apiPost("/api/pick-folder", {
      title,
      initial_dir: initialDir,
    });
  }

  // --- Batch View ---
  let folderPickerBusy = false;
  function bindFolderPicker(inputEl, titleKey) {
    const openPicker = async () => {
      if (folderPickerBusy) return;
      folderPickerBusy = true;
      try {
        const data = await pickFolderNativeOrApi(t(titleKey), inputEl.value.trim());
        if (!data.ok) {
          toast(data.error || t("batch_pick_err"), "err");
          return;
        }
        if (!data.cancelled && data.path) {
          inputEl.value = data.path;
        }
      } catch (e) {
        toast(t("batch_pick_err"), "err");
      } finally {
        folderPickerBusy = false;
      }
    };
    inputEl.addEventListener("click", openPicker);
    inputEl.addEventListener("keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        openPicker();
      }
    });
  }

  bindFolderPicker(batchIn, "batch_pick_in_title");
  bindFolderPicker(batchOut, "batch_pick_out_title");
  batchIn.title = t("batch_pick_hint");
  batchOut.title = t("batch_pick_hint");

  document.querySelectorAll(".preset-btn:not(.audit-preset-btn)").forEach((btn) => {
    btn.addEventListener("click", () => {
      batchIn.value = btn.dataset.in;
      batchOut.value = btn.dataset.out;
      batchTo.value = btn.dataset.to;
    });
  });

  runBatchBtn.addEventListener("click", async () => {
    runBatchBtn.disabled = true;
    runBatchBtn.textContent = t("btn_running");
    try {
      const data = await apiPost("/api/batch", {
        input_dir: batchIn.value.trim(),
        output_dir: batchOut.value.trim(),
        to: batchTo.value,
        cpp_std: state.cppStd,
        verify: batchVerify.checked,
      });
      runBatchBtn.disabled = false;
      runBatchBtn.textContent = t("btn_run_batch");

      if (!data.ok) {
        toast(data.error || t("batch_err"), "err");
        return;
      }

      batchKpis.classList.remove("hidden");
      kpiTotal.textContent = String(data.total);
      kpiPassed.textContent = String(data.passed);
      const totalUs = data.results.reduce((acc, r) => acc + (r.transpile_us || 0), 0);
      kpiAvg.textContent = data.results.length ? `${Math.round(totalUs / data.results.length)} µs` : "0 µs";

      batchTbody.innerHTML = "";
      for (const r of data.results) {
        const tr = document.createElement("tr");
        tr.className = "clickable";
        const pillClass = r.ok ? "pass" : "fail";
        const pillText = r.ok ? (r.verified ? t("pill_verified") : t("pill_transpiled")) : t("pill_error");
        const compileStr = r.verified
          ? `${r.orig_compile_ms}ms / ${r.target_compile_ms}ms`
          : "—";
        const errHtml =
          !r.ok && r.error
            ? `<div class="batch-err-detail">${escapeHtml(String(r.error).slice(0, 220))}</div>`
            : "";
        tr.innerHTML = `
          <td><code>${escapeHtml(r.input_file)}</code></td>
          <td><code>${escapeHtml(r.output_file)}</code></td>
          <td><span class="status-pill ${pillClass}">${pillText}</span>${errHtml}</td>
          <td><code>${r.transpile_us} µs</code></td>
          <td><code>${compileStr}</code></td>
        `;
        tr.addEventListener("click", async () => {
          const dir = batchIn.value.trim().replace(/[\\/]+$/, "");
          if (data.project_mode) {
            try {
              const pdata = await apiPost("/api/load-project-dir", { path: dir });
              if (pdata.ok) {
                loadProjectFiles(pdata.files || [], pdata.name || "oxide_project", pdata.from);
                switchView("transpiler");
              } else {
                toast(pdata.error || t("proj_dir_err"), "err");
              }
            } catch (_) {
              toast(t("proj_dir_err"), "err");
            }
            return;
          }
          const isAbs = dir.startsWith("/") || /^[A-Za-z]:/.test(dir);
          if (!isAbs) {
            const fullPath = `${dir}/${r.input_file}`;
            loadExampleByPath(fullPath);
            switchView("transpiler");
          }
        });
        batchTbody.appendChild(tr);
      }
      toast(t("batch_done", { passed: data.passed, total: data.total }));
    } catch (e) {
      runBatchBtn.disabled = false;
      runBatchBtn.textContent = t("btn_run_batch");
      toast(t("batch_conn_err"), "err");
    }
  });

  // --- Multi-File Project Mode ---
  function syncProjectLangUI() {
    const isCpp = state.projectFrom === "cpp";
    projFromBadge.textContent = isCpp ? "C++" : "Rust";
    projFromBadge.className = `lang-badge ${state.projectFrom}`;
    projToBadge.textContent = isCpp ? t("rust_crate_badge") : t("cpp_proj_badge");
    projToBadge.className = `lang-badge ${state.projectTo}`;
  }

  projectSwapBtn.addEventListener("click", async () => {
    projectSwapBtn.classList.toggle("rotated");
    const nextFrom = state.projectFrom === "cpp" ? "rust" : "cpp";
    state.projectFrom = nextFrom;
    state.projectTo = nextFrom === "cpp" ? "rust" : "cpp";
    state.from = state.projectFrom;
    state.to = state.projectTo;
    syncProjectLangUI();
    syncLangUI();
    await projectExamplesPromise;
    const match = state.projectExamples.find((p) => (p.from || "cpp") === nextFrom);
    if (match) {
      await loadProjectExampleByPath(match.path);
    }
  });

  async function setMode(mode) {
    if (state.mode === "single" && mode === "project") {
      state.singleCode = srcEditor.value;
      state.singleFrom = state.from;
      state.singleTo = state.to;
    }
    state.mode = mode;
    const isProj = mode === "project";
    modeSingleBtn.classList.toggle("active", !isProj);
    modeProjectBtn.classList.toggle("active", isProj);
    singleControls.classList.toggle("hidden", isProj);
    projectControls.classList.toggle("hidden", !isProj);
    fileSidebar.classList.toggle("hidden", !isProj);
    outputTabs.classList.toggle("hidden", !isProj);
    downloadZipBtn.classList.toggle("hidden", !isProj);
    verifyDrawer.classList.add("hidden");

    if (isProj) {
      state.from = state.projectFrom;
      state.to = state.projectTo;
      syncProjectLangUI();
      syncLangUI();
      if (state.projectFiles.length === 0) {
        await projectExamplesPromise;
      }
      if (state.projectFiles.length === 0 && state.projectExamples.length > 0) {
        await loadProjectExampleByPath(state.projectExamples[0].path);
      } else {
        renderProjectFileList();
        renderProjectOutputTabs();
        renderProjectAnalysis();
        const activeIn = state.projectFiles.find((f) => f.path === state.activeInputPath);
        srcEditor.value = activeIn ? activeIn.content : "";
        renderSource();
        const activeOut = state.projectOutputFiles.find((f) => f.path === state.activeOutputPath);
        renderTarget(activeOut ? activeOut.content : "");
      }
    } else {
      state.from = state.singleFrom || "cpp";
      state.to = state.singleTo || "rust";
      srcEditor.value = state.singleCode || "";
      syncLangUI();
      runTranspile();
    }
  }

  modeSingleBtn.addEventListener("click", () => setMode("single"));
  modeProjectBtn.addEventListener("click", () => setMode("project"));

  function loadProjectFiles(files, name = "oxide_project", explicitFrom = null) {
    const filtered = files.filter((f) => isSupportedCppPath(f.path));
    if (filtered.length === 0) {
      toast(t("no_cpp_files"), "err");
      return;
    }
    const hasCpp = filtered.some((f) => !/\.rs$/i.test(f.path));
    const detectedFrom = explicitFrom || (hasCpp ? "cpp" : "rust");
    state.projectFrom = detectedFrom;
    state.projectTo = detectedFrom === "cpp" ? "rust" : "cpp";
    state.projectName = name;
    state.projectFiles =
      detectedFrom === "rust"
        ? filtered.filter((f) => /\.rs$/i.test(f.path)).sort((a, b) => a.path.localeCompare(b.path))
        : filtered.filter((f) => !/\.rs$/i.test(f.path)).sort((a, b) => a.path.localeCompare(b.path));
    state.projectOutputFiles = [];
    state.activeOutputPath = null;
    state.projectAnalysis = null;
    verifyDrawer.classList.add("hidden");
    const mainFile = state.projectFiles.find((f) =>
      detectedFrom === "rust" ? f.path.endsWith("main.rs") : f.path.endsWith("main.cpp")
    );
    state.activeInputPath = mainFile ? mainFile.path : state.projectFiles[0].path;

    if (state.mode !== "project") {
      state.mode = "project";
      modeSingleBtn.classList.remove("active");
      modeProjectBtn.classList.add("active");
      singleControls.classList.add("hidden");
      projectControls.classList.remove("hidden");
      fileSidebar.classList.remove("hidden");
      outputTabs.classList.remove("hidden");
      downloadZipBtn.classList.remove("hidden");
    }
    state.from = state.projectFrom;
    state.to = state.projectTo;
    syncProjectLangUI();
    syncLangUI();
    renderProjectFileList();
    selectInputFile(state.activeInputPath);
    const transpilePromise = runProjectTranspile();
    toast(t("files_loaded", { count: state.projectFiles.length }));
    return transpilePromise;
  }

  function selectInputFile(path) {
    state.activeInputPath = path;
    const f = state.projectFiles.find((x) => x.path === path);
    srcEditor.value = f ? f.content : "";
    srcPaneLabel.textContent = f
      ? t("src_file_pane", { path: f.path })
      : t("src_pane", { lang: "C++" });
    renderSource();
    renderProjectFileList();
  }

  function renderProjectFileList() {
    projectFileCount.textContent = String(state.projectFiles.length);
    projectFileList.innerHTML = "";
    for (const f of state.projectFiles) {
      const row = document.createElement("div");
      row.className = `file-item${f.path === state.activeInputPath ? " active" : ""}`;
      const isRust = /\.rs$/i.test(f.path);
      const isHeader = /\.(h|hpp|hh|hxx)$/i.test(f.path);
      const badgeClass = isRust ? "rs" : isHeader ? "h" : "cpp";
      const badgeLabel = isRust ? "RS" : isHeader ? "H" : "CPP";
      row.innerHTML = `
        <span class="file-badge ${badgeClass}">${badgeLabel}</span>
        <span class="file-name" title="${escapeHtml(f.path)}">${escapeHtml(f.path)}</span>
        <button class="file-del-btn" title="${escapeHtml(t("remove_file"))}">&times;</button>
      `;
      row.addEventListener("click", (ev) => {
        if (ev.target.classList.contains("file-del-btn")) return;
        selectInputFile(f.path);
      });
      row.querySelector(".file-del-btn").addEventListener("click", (ev) => {
        ev.stopPropagation();
        state.projectFiles = state.projectFiles.filter((x) => x.path !== f.path);
        if (state.activeInputPath === f.path) {
          state.activeInputPath = state.projectFiles[0]?.path || null;
          selectInputFile(state.activeInputPath);
        } else {
          renderProjectFileList();
        }
        runProjectTranspile();
      });
      projectFileList.appendChild(row);
    }
  }

  function selectOutputFile(path) {
    state.activeOutputPath = path;
    const f = state.projectOutputFiles.find((x) => x.path === path);
    dstPaneLabel.textContent = f
      ? t("dst_file_pane", { path: f.path })
      : t("dst_pane", { lang: "Rust" });
    renderTarget(f ? f.content : "");
    renderProjectOutputTabs();
  }

  function renderProjectOutputTabs() {
    outputTabs.innerHTML = "";
    for (const f of state.projectOutputFiles) {
      const btn = document.createElement("button");
      btn.className = `output-tab${f.path === state.activeOutputPath ? " active" : ""}`;
      btn.textContent = f.path;
      btn.setAttribute("role", "tab");
      btn.addEventListener("click", () => selectOutputFile(f.path));
      outputTabs.appendChild(btn);
    }
  }

  function renderProjectAnalysis() {
    const a = state.projectAnalysis;
    if (!a) {
      projectAnalysisBar.innerHTML = "";
      return;
    }
    const cycCount = (a.circular_deps || []).length;
    const guardCount = (a.header_guards || []).length;
    const fdeclCount = (a.forward_decls || []).length;
    const modCount = (a.modules || []).length;
    projectAnalysisBar.innerHTML = `
      <div class="analysis-chip"><span>${escapeHtml(t("chip_modules"))}</span><strong>${modCount}</strong></div>
      <div class="analysis-chip"><span>${escapeHtml(t("chip_guards"))}</span><strong>${guardCount}</strong></div>
      <div class="analysis-chip"><span>${escapeHtml(t("chip_fdecl"))}</span><strong>${fdeclCount}</strong></div>
      <div class="analysis-chip ${cycCount > 0 ? "ok" : ""}"><span>${escapeHtml(t("chip_cycles"))}</span><strong>${cycCount > 0 ? escapeHtml(t("cycles_resolved", { count: cycCount })) : "0"}</strong></div>
    `;
  }

  async function loadProjectExamples() {
    try {
      const res = await fetch("/api/project-examples");
      const data = await res.json();
      if (!data.ok) return;
      state.projectExamples = data.projects || [];
      const cppGroup = document.createElement("optgroup");
      cppGroup.dataset.group = "proj-cpp";
      cppGroup.label = t("proj_cpp_group");
      const rsGroup = document.createElement("optgroup");
      rsGroup.dataset.group = "proj-rust";
      rsGroup.label = t("proj_rs_group");
      for (const p of state.projectExamples) {
        const opt = document.createElement("option");
        opt.value = p.path;
        opt.dataset.projName = p.name;
        opt.textContent = `${p.name} (${t("multi_file_tag")})`;
        if ((p.from || "cpp") === "rust") rsGroup.appendChild(opt);
        else cppGroup.appendChild(opt);
      }
      if (cppGroup.children.length > 0) projectExampleSelect.appendChild(cppGroup);
      if (rsGroup.children.length > 0) projectExampleSelect.appendChild(rsGroup);
    } catch (_) {}
  }

  async function loadProjectExampleByPath(path) {
    if (!path) return;
    try {
      const res = await fetch(`/api/project-example?path=${encodeURIComponent(path)}`);
      const data = await res.json();
      if (!data.ok) {
        toast(data.error || t("proj_load_fail"), "err");
        return;
      }
      projectExampleSelect.value = path;
      return await loadProjectFiles(data.files || [], data.name || "oxide_project", data.from);
    } catch (_) {
      toast(t("proj_load_err"), "err");
    }
  }

  async function runProjectTranspile() {
    if (state.projectFiles.length === 0) {
      state.projectOutputFiles = [];
      state.activeOutputPath = null;
      renderProjectOutputTabs();
      renderTarget("");
      renderQualityBadge(null);
      transpileStatus.textContent = t("status_ready");
      return;
    }
    if (state.abortCtrl) state.abortCtrl.abort();
    state.abortCtrl = new AbortController();

    try {
      const data = await apiPost(
        "/api/transpile-project",
        {
          project_name: state.projectName,
          from: state.projectFrom,
          files: state.projectFiles,
          ...getTranspileOptions(),
        },
        state.abortCtrl.signal
      );
      if (data.ok) {
        state.projectOutputFiles = data.files || [];
        state.projectAnalysis = data.analysis || null;
        if (
          !state.activeOutputPath ||
          !state.projectOutputFiles.some((f) => f.path === state.activeOutputPath)
        ) {
          const mainOut = state.projectOutputFiles.find(
            (f) => f.path === "src/main.rs" || f.path === "src/main.cpp"
          );
          state.activeOutputPath = mainOut
            ? mainOut.path
            : state.projectOutputFiles[0]?.path || null;
        }
        renderProjectOutputTabs();
        renderProjectAnalysis();
        if (state.activeView === "graph") {
          renderDependencyGraph({ animate: true });
        }
        selectOutputFile(state.activeOutputPath);
        renderQualityBadge(data.quality);
        statParse.textContent = "—";
        statPass.textContent = "—";
        statCodegen.textContent = "—";
        statTotal.textContent = `${data.total_us} µs`;
        statItems.textContent = t("items_files", { count: state.projectOutputFiles.length });
        transpileStatus.textContent = t("status_proj_ok");
        transpileStatus.classList.remove("err");
        triggerBridgePulse();
      } else {
        renderQualityBadge(null);
        renderErrorWithJumpLinks(transpileStatus, data.error || t("status_proj_err"));
        transpileStatus.classList.add("err");
      }
    } catch (e) {
      if (e.name !== "AbortError") {
        transpileStatus.textContent = t("status_conn_err");
        transpileStatus.classList.add("err");
      }
    }
  }

  async function runProjectVerify() {
    if (state.projectFiles.length === 0) {
      toast(t("verify_proj_enter"), "err");
      return;
    }
    verifyDrawer.classList.remove("hidden");
    verifyProgress.classList.add("loading");
    verifyStatusPill.className = "status-pill";
    verifyStatusPill.textContent = t("verify_proj_compiling");
    verifyTimes.textContent = "";
    benchmarkGrid.classList.add("hidden");
    stdoutGrid.classList.add("hidden");
    verifyErrorBox.classList.add("hidden");
    verifyBtn.disabled = true;

    const verifySanBox = document.getElementById("verify-sanitizer-box");
    const verifyCasesBox = document.getElementById("verify-cases-box");
    if (verifySanBox) { verifySanBox.classList.add("hidden"); verifySanBox.textContent = ""; }
    if (verifyCasesBox) { verifyCasesBox.classList.add("hidden"); verifyCasesBox.textContent = ""; }

    try {
      const data = await apiPost("/api/verify-project", {
        project_name: state.projectName,
        from: state.projectFrom,
        files: state.projectFiles,
        ...getTranspileOptions(),
      });
      verifyProgress.classList.remove("loading");
      verifyBtn.disabled = false;

      if (!data.ok) {
        verifyStatusPill.className = "status-pill fail";
        verifyStatusPill.textContent = t("verify_err_pill");
        renderErrorWithJumpLinks(verifyErrorBox, data.error || t("verify_unknown_err"));
        verifyErrorBox.classList.remove("hidden");
        return;
      }

      state.projectOutputFiles = data.files || [];
      state.projectAnalysis = data.analysis || null;
      renderProjectOutputTabs();
      renderProjectAnalysis();
      if (state.activeView === "graph") {
        renderDependencyGraph();
      }
      if (state.activeOutputPath) selectOutputFile(state.activeOutputPath);
      if (data.quality) renderQualityBadge(data.quality);

      const v = data.verify;
      verifyTimes.textContent = t("verify_times_single", {
        orig: v.orig_compile_ms,
        target: v.target_compile_ms,
      });
      renderBenchmarks(v);
      if (verifySanBox && v.sanitizer_report) {
        const sr = v.sanitizer_report;
        verifySanBox.textContent = `C++ Sanitizer: ${sr.cpp_sanitizer_message}\nRust Miri: ${sr.miri_message}`;
        verifySanBox.classList.remove("hidden");
      }
      if (verifyCasesBox && v.case_results && v.case_results.length > 0) {
        verifyCasesBox.textContent = v.case_results
          .map((c) => `[${c.passed ? "PASS" : "FAIL"}] ${c.label} (exit ${c.orig_exit}/${c.target_exit})`)
          .join("\n");
        verifyCasesBox.classList.remove("hidden");
      }
      if (v.success) {
        verifyStatusPill.className = "status-pill pass";
        verifyStatusPill.textContent = t("verify_pass_pill");
        origStdout.textContent = v.orig_stdout || t("verify_empty_out");
        targetStdout.textContent = v.target_stdout || t("verify_empty_out");
        stdoutGrid.classList.remove("hidden");
        toast(t("verify_proj_pass_toast"));
      } else {
        verifyStatusPill.className = "status-pill fail";
        verifyStatusPill.textContent = t("verify_fail_pill");
        renderErrorWithJumpLinks(verifyErrorBox, v.error || t("verify_mismatch"));
        verifyErrorBox.classList.remove("hidden");
      }
    } catch (e) {
      verifyProgress.classList.remove("loading");
      verifyBtn.disabled = false;
      verifyStatusPill.className = "status-pill fail";
      verifyStatusPill.textContent = t("verify_conn_pill");
      verifyErrorBox.textContent = String(e);
      verifyErrorBox.classList.remove("hidden");
    }
  }

  projectExampleSelect.addEventListener("change", () => {
    if (projectExampleSelect.value) loadProjectExampleByPath(projectExampleSelect.value);
  });

  multiFileUpload.addEventListener("change", async (e) => {
    const files = Array.from(e.target.files || []);
    if (files.length === 0) return;
    const loaded = await Promise.all(
      files.map(async (f) => ({ path: f.name, content: await f.text() }))
    );
    loadProjectFiles(loaded, "cpp_project");
    multiFileUpload.value = "";
  });

  if (selectProjectFolderBtn) {
    selectProjectFolderBtn.addEventListener("click", async () => {
      try {
        const picked = await pickFolderNativeOrApi(t("select_folder"), "");
        if (!picked.ok) {
          folderUpload.click();
          return;
        }
        if (picked.cancelled || !picked.path) return;
        const pdata = await apiPost("/api/load-project-dir", { path: picked.path });
        if (!pdata.ok) {
          toast(pdata.error || t("no_cpp_files"), "err");
          return;
        }
        loadProjectFiles(pdata.files || [], pdata.name || "oxide_project", pdata.from);
      } catch (_) {
        folderUpload.click();
      }
    });
  }

  folderUpload.addEventListener("change", async (e) => {
    const files = Array.from(e.target.files || []).filter((f) =>
      isSupportedCppPath(f.webkitRelativePath || f.name)
    );
    if (files.length === 0) {
      toast(t("no_cpp_files"), "err");
      folderUpload.value = "";
      return;
    }
    const firstRel = files[0].webkitRelativePath || "";
    const folderName = firstRel.includes("/") ? firstRel.split("/")[0] : "cpp_project";
    const loaded = await Promise.all(
      files.map(async (f) => ({ path: f.webkitRelativePath || f.name, content: await f.text() }))
    );
    loadProjectFiles(loaded, folderName);
    folderUpload.value = "";
  });

  // In-UI New File Modal
  const newFileModalBackdrop = document.getElementById("new-file-modal-backdrop");
  const newFileNameInput = document.getElementById("new-file-name-input");
  const newFileConfirmBtn = document.getElementById("new-file-confirm-btn");
  const newFileCancelBtn = document.getElementById("new-file-cancel-btn");

  function openNewFileModal() {
    if (!newFileModalBackdrop || !newFileNameInput) return;
    newFileNameInput.value = state.projectFrom === "rust" ? "src/helper.rs" : "helper.h";
    openDialogModal(newFileModalBackdrop);
    setTimeout(() => {
      newFileNameInput.focus();
      newFileNameInput.select();
    }, 30);
  }

  function closeNewFileModal() {
    closeTopLayer(newFileModalBackdrop);
  }

  function confirmNewFileModal() {
    const name = newFileNameInput?.value || "";
    if (!name.trim()) return;
    const clean = name.trim().replace(/^\/+/, "");
    closeNewFileModal();
    if (state.projectFiles.some((f) => f.path === clean)) {
      selectInputFile(clean);
      return;
    }
    state.projectFiles.push({ path: clean, content: "" });
    renderProjectFileList();
    selectInputFile(clean);
  }

  addProjectFileBtn.addEventListener("click", openNewFileModal);
  newFileCancelBtn?.addEventListener("click", closeNewFileModal);
  newFileConfirmBtn?.addEventListener("click", confirmNewFileModal);
  bindDialogLightDismiss(newFileModalBackdrop, closeNewFileModal);
  newFileNameInput?.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      confirmNewFileModal();
    } else if (e.key === "Escape") {
      closeNewFileModal();
    }
  });

  downloadZipBtn.addEventListener("click", async () => {
    if (state.projectOutputFiles.length === 0) {
      toast(t("zip_transpile_first"), "err");
      return;
    }
    const nativeSaveBin =
      window.webkit &&
      window.webkit.messageHandlers &&
      window.webkit.messageHandlers.saveBinaryFile;

    try {
      if (nativeSaveBin) {
        const data = await apiPost("/api/export-zip", {
          project_name: state.projectName,
          files: state.projectOutputFiles,
          base64: true,
        });
        if (data.ok) {
          nativeSaveBin.postMessage({ filename: data.filename, base64: data.base64 });
        } else {
          toast(data.error || t("zip_create_fail"), "err");
        }
        return;
      }

      const res = await fetch("/api/export-zip", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          project_name: state.projectName,
          files: state.projectOutputFiles,
        }),
      });
      if (!res.ok) {
        toast(t("zip_dl_fail"), "err");
        return;
      }
      const blob = await res.blob();
      const a = document.createElement("a");
      a.href = URL.createObjectURL(blob);
      a.download = `${state.projectName || "oxide_project"}.zip`;
      a.click();
      URL.revokeObjectURL(a.href);
      toast(t("zip_dl_ok"));
    } catch (_) {
      toast(t("zip_dl_err"), "err");
    }
  });

  // --- Source Map Cross-Highlighting ---
  function getCursorLine(textarea) {
    const pos = textarea.selectionStart || 0;
    return textarea.value.slice(0, pos).split("\n").length;
  }
  srcEditor.addEventListener("click", () => {
    if (state.mode === "single") highlightBySourceLine(getCursorLine(srcEditor));
  });
  srcEditor.addEventListener("keyup", () => {
    if (state.mode === "single") highlightBySourceLine(getCursorLine(srcEditor));
  });
  dstHighlightCode.addEventListener("click", (e) => {
    if (state.mode !== "single") return;
    const span = e.target.closest(".code-line");
    if (span && span.dataset.line) {
      highlightByTargetLine(parseInt(span.dataset.line, 10));
    }
  });

  // --- Interactive Dependency Graph (Pure SVG with Curved Bézier Edges & Smooth Physics) ---
  const graphSvg = document.getElementById("dep-graph-svg");
  const graphEmpty = document.getElementById("graph-empty");
  const graphStatsChip = document.getElementById("graph-stats-chip");
  const graphInspector = document.getElementById("graph-inspector");
  const graphLoadSampleBtn = document.getElementById("graph-load-sample-btn");
  const GRAPH_VIEW_W = 820;
  const GRAPH_VIEW_H = 460;
  const GRAPH_NODE_R = 24;
  let graphZoom = 1;
  let graphPan = { x: 0, y: 0 };
  let graphRootG = null;
  let graphSelectedId = null;
  let graphHoveredId = null;
  let graphLayoutKey = null;
  let graphPositions = {};
  let graphEdgeEls = [];
  let graphNodeEls = new Map();
  let graphAnimRaf = null;
  let activeGraphDrag = null;
  let activeGraphPan = null;

  function prefersReducedMotion() {
    return !!(window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches);
  }

  function clientToSvgPoint(clientX, clientY, targetEl) {
    if (!graphSvg || !targetEl || !targetEl.getScreenCTM) return { x: 0, y: 0 };
    const ctm = targetEl.getScreenCTM();
    if (!ctm) return { x: 0, y: 0 };
    const pt = graphSvg.createSVGPoint();
    pt.x = clientX;
    pt.y = clientY;
    const mapped = pt.matrixTransform(ctm.inverse());
    return { x: mapped.x, y: mapped.y };
  }

  function applyGraphTransform() {
    if (!graphRootG) return;
    graphRootG.setAttribute("transform", `translate(${graphPan.x.toFixed(2)}, ${graphPan.y.toFixed(2)}) scale(${graphZoom.toFixed(4)})`);
  }

  function buildCurvePath(p1, p2, isCycle) {
    const dx = p2.x - p1.x;
    const dy = p2.y - p1.y;
    const dist = Math.hypot(dx, dy);
    if (dist < 1) {
      const r = GRAPH_NODE_R + 14;
      return `M ${(p1.x + GRAPH_NODE_R).toFixed(1)} ${p1.y.toFixed(1)} A ${r} ${r} 0 1 1 ${(p1.x + GRAPH_NODE_R - 0.1).toFixed(1)} ${(p1.y + 1).toFixed(1)}`;
    }
    const mx = (p1.x + p2.x) / 2;
    const my = (p1.y + p2.y) / 2;
    const curve = isCycle ? Math.min(48, Math.max(28, dist * 0.18)) : Math.min(26, Math.max(12, dist * 0.09));
    const cx = mx + (-dy / dist) * curve;
    const cy = my + (dx / dist) * curve;

    // Trim start and end along the quadratic Bézier tangents so arrowheads kiss the node rim cleanly
    const t1x = cx - p1.x;
    const t1y = cy - p1.y;
    const t1Len = Math.max(1, Math.hypot(t1x, t1y));
    const startOffset = Math.min(GRAPH_NODE_R + 3, dist * 0.4);
    const sx = p1.x + (t1x / t1Len) * startOffset;
    const sy = p1.y + (t1y / t1Len) * startOffset;

    const t2x = p2.x - cx;
    const t2y = p2.y - cy;
    const t2Len = Math.max(1, Math.hypot(t2x, t2y));
    const endOffset = Math.min(GRAPH_NODE_R + 7, dist * 0.45);
    const ex = p2.x - (t2x / t2Len) * endOffset;
    const ey = p2.y - (t2y / t2Len) * endOffset;

    return `M ${sx.toFixed(1)} ${sy.toFixed(1)} Q ${cx.toFixed(1)} ${cy.toFixed(1)} ${ex.toFixed(1)} ${ey.toFixed(1)}`;
  }

  function computeDefaultPositions(nodes) {
    const cx = GRAPH_VIEW_W / 2;
    const cy = GRAPH_VIEW_H / 2;
    const count = Math.max(1, nodes.length);
    const rx = count === 1 ? 0 : Math.min(GRAPH_VIEW_W * 0.34, 150 + count * 14);
    const ry = count === 1 ? 0 : Math.min(GRAPH_VIEW_H * 0.34, 125 + count * 8);
    const pos = {};
    nodes.forEach((n, idx) => {
      const ang = (idx / count) * Math.PI * 2 - Math.PI / 2;
      pos[n.id] = {
        x: cx + rx * Math.cos(ang),
        y: cy + ry * Math.sin(ang),
      };
    });
    return pos;
  }

  function updateAllGraphGeometry() {
    for (const [id, gEl] of graphNodeEls.entries()) {
      const p = graphPositions[id];
      if (p) gEl.setAttribute("transform", `translate(${p.x.toFixed(2)}, ${p.y.toFixed(2)})`);
    }
    for (const item of graphEdgeEls) {
      const p1 = graphPositions[item.edge.from];
      const p2 = graphPositions[item.edge.to];
      if (p1 && p2) {
        item.el.setAttribute("d", buildCurvePath(p1, p2, item.edge.is_cycle));
      }
    }
  }

  function animateGraphToTargets(targetPositions, opts = {}) {
    const resetCamera = Boolean(opts.resetCamera);
    if (graphAnimRaf) {
      cancelAnimationFrame(graphAnimRaf);
      graphAnimRaf = null;
    }
    const startPositions = {};
    for (const id of Object.keys(targetPositions)) {
      const cur = graphPositions[id];
      startPositions[id] = cur ? { x: cur.x, y: cur.y } : { x: GRAPH_VIEW_W / 2, y: GRAPH_VIEW_H / 2 };
    }
    const startZoom = graphZoom;
    const startPan = { x: graphPan.x, y: graphPan.y };

    if (prefersReducedMotion()) {
      for (const id of Object.keys(targetPositions)) {
        graphPositions[id] = { ...targetPositions[id] };
      }
      if (resetCamera) {
        graphZoom = 1;
        graphPan = { x: 0, y: 0 };
        applyGraphTransform();
      }
      updateAllGraphGeometry();
      return;
    }

    const duration = 380;
    const t0 = performance.now();
    function tick(now) {
      const raw = Math.min(1, (now - t0) / duration);
      // Cubic ease-out
      const ease = 1 - Math.pow(1 - raw, 3);
      for (const id of Object.keys(targetPositions)) {
        const s = startPositions[id];
        const e = targetPositions[id];
        if (!graphPositions[id]) graphPositions[id] = { x: s.x, y: s.y };
        graphPositions[id].x = s.x + (e.x - s.x) * ease;
        graphPositions[id].y = s.y + (e.y - s.y) * ease;
      }
      if (resetCamera) {
        graphZoom = startZoom + (1 - startZoom) * ease;
        graphPan.x = startPan.x * (1 - ease);
        graphPan.y = startPan.y * (1 - ease);
        applyGraphTransform();
      }
      updateAllGraphGeometry();
      if (raw < 1) {
        graphAnimRaf = requestAnimationFrame(tick);
      } else {
        graphAnimRaf = null;
      }
    }
    graphAnimRaf = requestAnimationFrame(tick);
  }

  function updateGraphFocusHighlight() {
    if (!graphSvg) return;
    const focusId = graphHoveredId || graphSelectedId;
    graphSvg.classList.toggle("has-focus", Boolean(focusId));
    const connectedIds = new Set();
    if (focusId) connectedIds.add(focusId);

    for (const item of graphEdgeEls) {
      const isRelated = Boolean(focusId && (item.edge.from === focusId || item.edge.to === focusId));
      item.el.classList.toggle("is-related", isRelated);
      item.el.classList.toggle("flow-active", isRelated && !item.edge.is_cycle);
      if (isRelated) {
        connectedIds.add(item.edge.from);
        connectedIds.add(item.edge.to);
        item.el.setAttribute("marker-end", item.edge.is_cycle ? "url(#arrow-cycle)" : "url(#arrow-active)");
      } else {
        item.el.setAttribute("marker-end", item.edge.is_cycle ? "url(#arrow-cycle)" : "url(#arrow-normal)");
      }
    }

    for (const [id, gEl] of graphNodeEls.entries()) {
      gEl.classList.toggle("is-selected", id === graphSelectedId);
      gEl.classList.toggle("is-related", Boolean(focusId && connectedIds.has(id)));
    }
  }

  function openGraphInspector(nodeId) {
    const graph = state.projectAnalysis && state.projectAnalysis.graph;
    if (!graph || !graphInspector) return;
    const node = graph.nodes.find((n) => n.id === nodeId);
    if (!node) {
      graphSelectedId = null;
      graphInspector.classList.add("hidden");
      updateGraphFocusHighlight();
      return;
    }
    graphSelectedId = node.id;
    updateGraphFocusHighlight();

    const outgoing = graph.edges.filter((e) => e.from === node.id).map((e) => e.to);
    const incoming = graph.edges.filter((e) => e.to === node.id).map((e) => e.from);
    const renderChips = (list) => {
      if (!list.length) return `<span class="graph-insp-none">${escapeHtml(t("graph_none"))}</span>`;
      return `<div class="graph-insp-chips">${list
        .map((id) => `<button type="button" class="graph-insp-chip" data-node-id="${escapeHtml(id)}">${escapeHtml(id)}</button>`)
        .join("")}</div>`;
    };

    graphInspector.classList.remove("hidden");
    graphInspector.innerHTML = `
      <div class="graph-insp-head">
        <h3>${escapeHtml(node.id)}</h3>
        <button type="button" class="icon-btn graph-insp-close" aria-label="${escapeHtml(t("close_label"))}">
          <svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><line x1="18" y1="6" x2="6" y2="18"></line><line x1="6" y1="6" x2="18" y2="18"></line></svg>
        </button>
      </div>
      <div class="graph-insp-meta">
        <span><strong>${escapeHtml(t("graph_kind"))}:</strong> ${escapeHtml(node.kind)}</span>
        <span class="${node.in_cycle ? "cycle-tag" : ""}"><strong>${escapeHtml(t("graph_cycle"))}:</strong> ${escapeHtml(node.in_cycle ? t("graph_cycle_yes") : t("graph_cycle_no"))}</span>
      </div>
      <div class="graph-insp-section">
        <span class="graph-insp-label">${escapeHtml(t("graph_depends_on"))}</span>
        ${renderChips(outgoing)}
      </div>
      <div class="graph-insp-section">
        <span class="graph-insp-label">${escapeHtml(t("graph_used_by"))}</span>
        ${renderChips(incoming)}
      </div>
    `;

    graphInspector.querySelector(".graph-insp-close")?.addEventListener("click", () => {
      graphSelectedId = null;
      graphInspector.classList.add("hidden");
      updateGraphFocusHighlight();
    });
    graphInspector.querySelectorAll(".graph-insp-chip").forEach((btn) => {
      btn.addEventListener("click", () => openGraphInspector(btn.dataset.nodeId));
    });
  }

  function zoomGraphAround(nextZoom, pivotSvgX, pivotSvgY) {
    const clamped = Math.max(0.45, Math.min(2.6, nextZoom));
    const ratio = clamped / graphZoom;
    graphPan.x = pivotSvgX - (pivotSvgX - graphPan.x) * ratio;
    graphPan.y = pivotSvgY - (pivotSvgY - graphPan.y) * ratio;
    graphZoom = clamped;
    applyGraphTransform();
  }

  window.addEventListener("pointermove", (ev) => {
    if (activeGraphDrag && graphRootG) {
      const { node, pos, gEl, offsetX, offsetY, startClientX, startClientY } = activeGraphDrag;
      if (!activeGraphDrag.moved && Math.hypot(ev.clientX - startClientX, ev.clientY - startClientY) > 4) {
        activeGraphDrag.moved = true;
      }
      const pt = clientToSvgPoint(ev.clientX, ev.clientY, graphRootG);
      pos.x = pt.x + offsetX;
      pos.y = pt.y + offsetY;
      gEl.setAttribute("transform", `translate(${pos.x.toFixed(2)}, ${pos.y.toFixed(2)})`);
      for (const item of graphEdgeEls) {
        if (item.edge.from === node.id || item.edge.to === node.id) {
          const p1 = graphPositions[item.edge.from];
          const p2 = graphPositions[item.edge.to];
          if (p1 && p2) item.el.setAttribute("d", buildCurvePath(p1, p2, item.edge.is_cycle));
        }
      }
      return;
    }
    if (activeGraphPan && graphSvg) {
      const pt = clientToSvgPoint(ev.clientX, ev.clientY, graphSvg);
      graphPan.x = activeGraphPan.startPanX + (pt.x - activeGraphPan.startSvgX);
      graphPan.y = activeGraphPan.startPanY + (pt.y - activeGraphPan.startSvgY);
      if (Math.hypot(ev.clientX - activeGraphPan.startClientX, ev.clientY - activeGraphPan.startClientY) > 4) {
        activeGraphPan.moved = true;
      }
      applyGraphTransform();
    }
  });

  function endGraphPointerInteraction() {
    if (activeGraphDrag) {
      activeGraphDrag.gEl.classList.remove("is-dragging");
      activeGraphDrag = null;
    }
    if (activeGraphPan) {
      graphSvg?.classList.remove("is-panning");
      activeGraphPan = null;
    }
  }
  window.addEventListener("pointerup", endGraphPointerInteraction);
  window.addEventListener("pointercancel", endGraphPointerInteraction);

  if (graphSvg) {
    graphSvg.addEventListener("pointerdown", (ev) => {
      if (ev.button !== 0 || ev.target.closest(".graph-node")) return;
      if (graphAnimRaf) {
        cancelAnimationFrame(graphAnimRaf);
        graphAnimRaf = null;
      }
      const pt = clientToSvgPoint(ev.clientX, ev.clientY, graphSvg);
      activeGraphPan = {
        startSvgX: pt.x,
        startSvgY: pt.y,
        startPanX: graphPan.x,
        startPanY: graphPan.y,
        startClientX: ev.clientX,
        startClientY: ev.clientY,
        moved: false,
      };
      graphSvg.classList.add("is-panning");
    });

    graphSvg.addEventListener("click", (ev) => {
      if (ev.target.closest(".graph-node")) return;
      if (graphSelectedId) {
        graphSelectedId = null;
        if (graphInspector) graphInspector.classList.add("hidden");
        updateGraphFocusHighlight();
      }
    });

    graphSvg.addEventListener("dblclick", (ev) => {
      if (ev.target.closest(".graph-node")) return;
      const graph = state.projectAnalysis && state.projectAnalysis.graph;
      if (!graph || !graph.nodes || graph.nodes.length === 0) return;
      animateGraphToTargets(computeDefaultPositions(graph.nodes), { resetCamera: true });
    });

    graphSvg.addEventListener("wheel", (ev) => {
      if (graphSvg.classList.contains("hidden")) return;
      ev.preventDefault();
      const pt = clientToSvgPoint(ev.clientX, ev.clientY, graphSvg);
      const factor = ev.deltaY < 0 ? 1.12 : 0.89;
      zoomGraphAround(graphZoom * factor, pt.x, pt.y);
    }, { passive: false });
  }

  function renderDependencyGraph(opts = {}) {
    if (!graphSvg) return;
    if (graphAnimRaf) {
      cancelAnimationFrame(graphAnimRaf);
      graphAnimRaf = null;
    }
    const graph = state.projectAnalysis && state.projectAnalysis.graph;
    if (!graph || !graph.nodes || graph.nodes.length === 0) {
      graphSvg.classList.add("hidden");
      if (graphEmpty) graphEmpty.classList.remove("hidden");
      if (graphStatsChip) graphStatsChip.textContent = t("graph_nodes_edges", { nodes: 0, edges: 0 });
      if (graphInspector) graphInspector.classList.add("hidden");
      graphSelectedId = null;
      graphHoveredId = null;
      graphLayoutKey = null;
      graphPositions = {};
      return;
    }

    if (graphEmpty) graphEmpty.classList.add("hidden");
    graphSvg.classList.remove("hidden");
    if (graphStatsChip) {
      graphStatsChip.textContent = t("graph_nodes_edges", {
        nodes: graph.nodes.length,
        edges: graph.edges.length,
      });
    }

    const nextKey = graph.nodes.map((n) => n.id).sort().join("|");
    const isNewGraph = nextKey !== graphLayoutKey;
    const defaultPos = computeDefaultPositions(graph.nodes);

    if (isNewGraph || opts.resetLayout) {
      graphLayoutKey = nextKey;
      graphZoom = 1;
      graphPan = { x: 0, y: 0 };
      if (isNewGraph) {
        graphSelectedId = null;
        graphHoveredId = null;
        if (graphInspector) graphInspector.classList.add("hidden");
      }
      if (opts.animate && !prefersReducedMotion()) {
        const cx = GRAPH_VIEW_W / 2;
        const cy = GRAPH_VIEW_H / 2;
        graphPositions = {};
        for (const n of graph.nodes) {
          const target = defaultPos[n.id];
          graphPositions[n.id] = {
            x: cx + (target.x - cx) * 0.58,
            y: cy + (target.y - cy) * 0.58,
          };
        }
      } else {
        graphPositions = {};
        for (const n of graph.nodes) {
          graphPositions[n.id] = { ...defaultPos[n.id] };
        }
      }
    } else {
      for (const n of graph.nodes) {
        if (!graphPositions[n.id]) graphPositions[n.id] = { ...defaultPos[n.id] };
      }
    }

    const svgNs = "http://www.w3.org/2000/svg";
    graphSvg.setAttribute("viewBox", `0 0 ${GRAPH_VIEW_W} ${GRAPH_VIEW_H}`);
    graphSvg.setAttribute("preserveAspectRatio", "xMidYMid meet");
    graphSvg.innerHTML = "";

    const defs = document.createElementNS(svgNs, "defs");
    defs.innerHTML = `
      <marker id="arrow-normal" viewBox="0 0 10 10" refX="8" refY="5" markerUnits="userSpaceOnUse" markerWidth="8" markerHeight="8" orient="auto-start-reverse">
        <path d="M 1 1.5 L 9 5 L 1 8.5 z" fill="var(--text-muted)" />
      </marker>
      <marker id="arrow-active" viewBox="0 0 10 10" refX="8" refY="5" markerUnits="userSpaceOnUse" markerWidth="9" markerHeight="9" orient="auto-start-reverse">
        <path d="M 1 1.5 L 9 5 L 1 8.5 z" fill="var(--cpp)" />
      </marker>
      <marker id="arrow-cycle" viewBox="0 0 10 10" refX="8" refY="5" markerUnits="userSpaceOnUse" markerWidth="9" markerHeight="9" orient="auto-start-reverse">
        <path d="M 1 1.5 L 9 5 L 1 8.5 z" fill="var(--accent)" />
      </marker>
    `;
    graphSvg.appendChild(defs);

    const rootG = document.createElementNS(svgNs, "g");
    graphRootG = rootG;
    applyGraphTransform();
    graphSvg.appendChild(rootG);

    const edgesLayer = document.createElementNS(svgNs, "g");
    edgesLayer.setAttribute("class", "graph-edges-layer");
    rootG.appendChild(edgesLayer);

    const nodesLayer = document.createElementNS(svgNs, "g");
    nodesLayer.setAttribute("class", "graph-nodes-layer");
    rootG.appendChild(nodesLayer);

    graphEdgeEls = [];
    for (const e of graph.edges) {
      const p1 = graphPositions[e.from];
      const p2 = graphPositions[e.to];
      if (!p1 || !p2) continue;
      const path = document.createElementNS(svgNs, "path");
      path.setAttribute("d", buildCurvePath(p1, p2, e.is_cycle));
      path.setAttribute("class", `graph-edge${e.is_cycle ? " cycle" : ""}`);
      path.setAttribute("marker-end", e.is_cycle ? "url(#arrow-cycle)" : "url(#arrow-normal)");
      edgesLayer.appendChild(path);
      graphEdgeEls.push({ edge: e, el: path });
    }

    graphNodeEls = new Map();
    for (const n of graph.nodes) {
      const p = graphPositions[n.id];
      const g = document.createElementNS(svgNs, "g");
      g.setAttribute("transform", `translate(${p.x.toFixed(2)}, ${p.y.toFixed(2)})`);
      g.setAttribute("class", `graph-node${n.in_cycle ? " in-cycle" : ""}`);

      const halo = document.createElementNS(svgNs, "circle");
      halo.setAttribute("r", String(GRAPH_NODE_R + 6));
      halo.setAttribute("class", `node-halo kind-${n.kind}`);
      g.appendChild(halo);

      const circle = document.createElementNS(svgNs, "circle");
      circle.setAttribute("r", String(GRAPH_NODE_R));
      circle.setAttribute("class", `node-circle kind-${n.kind}`);
      g.appendChild(circle);

      const badge = document.createElementNS(svgNs, "text");
      badge.setAttribute("y", "4");
      badge.setAttribute("text-anchor", "middle");
      badge.setAttribute("class", `node-badge kind-${n.kind}`);
      badge.textContent = n.kind === "header" ? "H" : n.kind === "rust" ? "RS" : "CPP";
      g.appendChild(badge);

      const labelText = n.label || n.id;
      const pillWidth = Math.max(46, Math.min(168, labelText.length * 6.8 + 14));
      const labelBg = document.createElementNS(svgNs, "rect");
      labelBg.setAttribute("x", (-pillWidth / 2).toFixed(1));
      labelBg.setAttribute("y", "29");
      labelBg.setAttribute("width", pillWidth.toFixed(1));
      labelBg.setAttribute("height", "20");
      labelBg.setAttribute("rx", "5");
      labelBg.setAttribute("class", "node-label-bg");
      g.appendChild(labelBg);

      const label = document.createElementNS(svgNs, "text");
      label.setAttribute("y", "42.5");
      label.setAttribute("text-anchor", "middle");
      label.setAttribute("class", "node-label");
      label.textContent = labelText;
      g.appendChild(label);

      g.addEventListener("pointerenter", () => {
        graphHoveredId = n.id;
        updateGraphFocusHighlight();
      });
      g.addEventListener("pointerleave", () => {
        if (graphHoveredId === n.id) {
          graphHoveredId = null;
          updateGraphFocusHighlight();
        }
      });

      g.addEventListener("pointerdown", (ev) => {
        if (ev.button !== 0) return;
        ev.stopPropagation();
        if (graphAnimRaf) {
          cancelAnimationFrame(graphAnimRaf);
          graphAnimRaf = null;
        }
        // Bring dragged node to front so it glides cleanly above siblings
        nodesLayer.appendChild(g);
        const startPt = clientToSvgPoint(ev.clientX, ev.clientY, rootG);
        activeGraphDrag = {
          node: n,
          pos: p,
          gEl: g,
          offsetX: p.x - startPt.x,
          offsetY: p.y - startPt.y,
          startClientX: ev.clientX,
          startClientY: ev.clientY,
          moved: false,
        };
        g.classList.add("is-dragging");
      });

      g.addEventListener("click", (ev) => {
        ev.stopPropagation();
        if (g.dataset.skipClick === "1") {
          delete g.dataset.skipClick;
          return;
        }
        openGraphInspector(n.id);
      });

      g.addEventListener("pointerup", () => {
        if (activeGraphDrag && activeGraphDrag.gEl === g && activeGraphDrag.moved) {
          g.dataset.skipClick = "1";
        }
      });

      nodesLayer.appendChild(g);
      graphNodeEls.set(n.id, g);
    }

    updateGraphFocusHighlight();

    if ((isNewGraph || opts.resetLayout) && opts.animate && !prefersReducedMotion()) {
      animateGraphToTargets(defaultPos, { resetCamera: false });
    }
  }

  document.getElementById("graph-zoom-in")?.addEventListener("click", () => {
    zoomGraphAround(graphZoom + 0.2, GRAPH_VIEW_W / 2, GRAPH_VIEW_H / 2);
  });
  document.getElementById("graph-zoom-out")?.addEventListener("click", () => {
    zoomGraphAround(graphZoom - 0.2, GRAPH_VIEW_W / 2, GRAPH_VIEW_H / 2);
  });
  document.getElementById("graph-zoom-reset")?.addEventListener("click", () => {
    const graph = state.projectAnalysis && state.projectAnalysis.graph;
    if (!graph || !graph.nodes || graph.nodes.length === 0) {
      graphZoom = 1;
      graphPan = { x: 0, y: 0 };
      renderDependencyGraph();
      return;
    }
    graphSelectedId = null;
    graphHoveredId = null;
    if (graphInspector) graphInspector.classList.add("hidden");
    updateGraphFocusHighlight();
    animateGraphToTargets(computeDefaultPositions(graph.nodes), { resetCamera: true });
  });
  graphLoadSampleBtn?.addEventListener("click", async () => {
    if (graphLoadSampleBtn.disabled) return;
    graphLoadSampleBtn.disabled = true;
    try {
      await loadProjectExampleByPath("examples/cpp_multifile_project");
      if (state.activeView === "graph") {
        renderDependencyGraph({ animate: true, resetLayout: true });
      }
    } finally {
      graphLoadSampleBtn.disabled = false;
    }
  });

  // --- Settings Diff View ---
  const diffACppStd = document.getElementById("diff-a-cppstd");
  const diffANaming = document.getElementById("diff-a-naming");
  const diffAStrict = document.getElementById("diff-a-strict");
  const diffAExc = document.getElementById("diff-a-exc");
  const diffBCppStd = document.getElementById("diff-b-cppstd");
  const diffBNaming = document.getElementById("diff-b-naming");
  const diffBStrict = document.getElementById("diff-b-strict");
  const diffBExc = document.getElementById("diff-b-exc");
  const diffAQuality = document.getElementById("diff-a-quality");
  const diffBQuality = document.getElementById("diff-b-quality");
  const diffSummaryChip = document.getElementById("diff-summary-chip");
  const diffTbody = document.getElementById("diff-tbody");
  const runDiffBtn = document.getElementById("run-diff-btn");
  const diffInfoNote = document.getElementById("diff-info-note");
  const diffOnlyChanges = document.getElementById("diff-only-changes");
  let lastDiffLines = [];
  let lastDiffTargetLang = null;

  function buildPairedDiffRows(diffLines) {
    const rows = [];
    let i = 0;
    while (i < diffLines.length) {
      const dl = diffLines[i];
      if (dl.tag === "equal") {
        rows.push({
          kind: "equal",
          left_line: dl.left_line,
          right_line: dl.right_line,
          left_text: dl.left_text || "",
          right_text: dl.right_text || "",
        });
        i += 1;
        continue;
      }
      const dels = [];
      const ins = [];
      while (i < diffLines.length && diffLines[i].tag === "delete") {
        dels.push(diffLines[i]);
        i += 1;
      }
      while (i < diffLines.length && diffLines[i].tag === "insert") {
        ins.push(diffLines[i]);
        i += 1;
      }
      const count = Math.max(dels.length, ins.length);
      for (let k = 0; k < count; k += 1) {
        const d = dels[k];
        const a = ins[k];
        if (d && a) {
          rows.push({
            kind: "change",
            left_line: d.left_line,
            right_line: a.right_line,
            left_text: d.left_text || "",
            right_text: a.right_text || "",
          });
        } else if (d) {
          rows.push({
            kind: "delete",
            left_line: d.left_line,
            right_line: null,
            left_text: d.left_text || "",
            right_text: "",
          });
        } else if (a) {
          rows.push({
            kind: "insert",
            left_line: null,
            right_line: a.right_line,
            left_text: "",
            right_text: a.right_text || "",
          });
        }
      }
    }
    return rows;
  }

  function renderInlineDiffPair(leftStr, rightStr) {
    if (leftStr === rightStr) {
      const esc = escapeHtml(leftStr);
      return [esc, esc];
    }
    let p = 0;
    const minLen = Math.min(leftStr.length, rightStr.length);
    while (p < minLen && leftStr.charCodeAt(p) === rightStr.charCodeAt(p)) {
      p += 1;
    }
    let s = 0;
    const maxSuffix = minLen - p;
    while (
      s < maxSuffix &&
      leftStr.charCodeAt(leftStr.length - 1 - s) === rightStr.charCodeAt(rightStr.length - 1 - s)
    ) {
      s += 1;
    }
    const leftMid = leftStr.slice(p, leftStr.length - s);
    const rightMid = rightStr.slice(p, rightStr.length - s);
    const leftHtml =
      escapeHtml(leftStr.slice(0, p)) +
      (leftMid ? `<mark class="diff-inline-del">${escapeHtml(leftMid)}</mark>` : "") +
      escapeHtml(s > 0 ? leftStr.slice(leftStr.length - s) : "");
    const rightHtml =
      escapeHtml(rightStr.slice(0, p)) +
      (rightMid ? `<mark class="diff-inline-add">${escapeHtml(rightMid)}</mark>` : "") +
      escapeHtml(s > 0 ? rightStr.slice(rightStr.length - s) : "");
    return [leftHtml, rightHtml];
  }

  function createDiffRowEl(row) {
    const tr = document.createElement("tr");
    tr.className = `diff-row diff-${row.kind}`;
    let leftCls = "";
    let rightCls = "";
    let leftSign = "";
    let rightSign = "";
    let leftHtml = escapeHtml(row.left_text);
    let rightHtml = escapeHtml(row.right_text);

    if (row.kind === "delete") {
      leftCls = "diff-cell-del";
      rightCls = "diff-cell-empty";
      leftSign = "−";
    } else if (row.kind === "insert") {
      leftCls = "diff-cell-empty";
      rightCls = "diff-cell-add";
      rightSign = "+";
    } else if (row.kind === "change") {
      leftCls = "diff-cell-del";
      rightCls = "diff-cell-add";
      leftSign = "−";
      rightSign = "+";
      [leftHtml, rightHtml] = renderInlineDiffPair(row.left_text, row.right_text);
    }

    tr.innerHTML = `
      <td class="diff-ln ${leftCls}">${row.left_line ?? ""}</td>
      <td class="diff-sign ${leftCls}">${leftSign}</td>
      <td class="diff-code ${leftCls}">${leftHtml}</td>
      <td class="diff-ln diff-ln-right ${rightCls}">${row.right_line ?? ""}</td>
      <td class="diff-sign ${rightCls}">${rightSign}</td>
      <td class="diff-code ${rightCls}">${rightHtml}</td>
    `;
    return tr;
  }

  function renderDiffTable(diffLines) {
    if (!diffTbody) return;
    diffTbody.innerHTML = "";
    const rows = buildPairedDiffRows(diffLines || []);
    if (rows.length === 0) {
      diffTbody.innerHTML = `<tr><td colspan="6" class="empty-row">${escapeHtml(t("diff_empty"))}</td></tr>`;
      return;
    }

    const onlyChanges = Boolean(diffOnlyChanges?.checked);
    const hasChanges = rows.some((r) => r.kind !== "equal");
    if (!onlyChanges || !hasChanges) {
      for (const row of rows) {
        diffTbody.appendChild(createDiffRowEl(row));
      }
      return;
    }

    const CONTEXT = 3;
    const visible = new Array(rows.length).fill(false);
    for (let i = 0; i < rows.length; i += 1) {
      if (rows[i].kind !== "equal") {
        const start = Math.max(0, i - CONTEXT);
        const end = Math.min(rows.length - 1, i + CONTEXT);
        for (let k = start; k <= end; k += 1) {
          visible[k] = true;
        }
      }
    }

    let i = 0;
    while (i < rows.length) {
      if (visible[i]) {
        diffTbody.appendChild(createDiffRowEl(rows[i]));
        i += 1;
      } else {
        const hiddenStart = i;
        while (i < rows.length && !visible[i]) {
          i += 1;
        }
        const hiddenRows = rows.slice(hiddenStart, i);
        if (hiddenRows.length <= 2) {
          for (const hr of hiddenRows) {
            diffTbody.appendChild(createDiffRowEl(hr));
          }
        } else {
          const hunkTr = document.createElement("tr");
          hunkTr.className = "diff-hunk-row";
          hunkTr.innerHTML = `<td colspan="6">⋯ ${hiddenRows.length} ${escapeHtml(t("diff_unchanged_hunk"))}</td>`;
          hunkTr.addEventListener("click", () => {
            const frag = document.createDocumentFragment();
            for (const hr of hiddenRows) {
              frag.appendChild(createDiffRowEl(hr));
            }
            hunkTr.replaceWith(frag);
          });
          diffTbody.appendChild(hunkTr);
        }
      }
    }
  }

  function getCurrentDiffTargetLang() {
    return state.mode === "project"
      ? (state.projectFrom === "cpp" ? "rust" : "cpp")
      : state.to;
  }

  function syncDiffDefaultsForDirection(targetLang) {
    if (lastDiffTargetLang === targetLang) return;
    lastDiffTargetLang = targetLang;
    if (targetLang === "rust") {
      if (diffACppStd) diffACppStd.value = "c++20";
      if (diffBCppStd) diffBCppStd.value = "c++20";
      if (diffANaming) diffANaming.value = "preserve";
      if (diffBNaming) diffBNaming.value = "preserve";
      if (diffAStrict) diffAStrict.checked = false;
      if (diffBStrict) diffBStrict.checked = true;
      if (diffAExc) diffAExc.checked = false;
      if (diffBExc) diffBExc.checked = false;
    } else {
      if (diffACppStd) diffACppStd.value = "c++17";
      if (diffBCppStd) diffBCppStd.value = "c++23";
      if (diffANaming) diffANaming.value = "preserve";
      if (diffBNaming) diffBNaming.value = "idiomatic";
      if (diffAStrict) diffAStrict.checked = false;
      if (diffBStrict) diffBStrict.checked = false;
      if (diffAExc) diffAExc.checked = false;
      if (diffBExc) diffBExc.checked = false;
    }
  }

  async function runDiff() {
    const isMulti = state.mode === "project";
    const code = srcEditor.value;
    if (!isMulti && !code.trim()) {
      toast(t("verify_enter_code"), "err");
      return;
    }
    if (isMulti && state.projectFiles.length === 0) {
      toast(t("verify_proj_enter"), "err");
      return;
    }
    const targetLang = isMulti ? (state.projectFrom === "cpp" ? "rust" : "cpp") : state.to;
    syncDiffDefaultsForDirection(targetLang);
    const payload = {
      config_a: {
        cpp_std: diffACppStd?.value || "c++17",
        naming_style: diffANaming?.value || "preserve",
        strict_safe: Boolean(diffAStrict?.checked),
        cpp_exceptions: Boolean(diffAExc?.checked),
      },
      config_b: {
        cpp_std: diffBCppStd?.value || "c++23",
        naming_style: diffBNaming?.value || "preserve",
        strict_safe: Boolean(diffBStrict?.checked),
        cpp_exceptions: Boolean(diffBExc?.checked),
      },
    };
    if (isMulti) {
      payload.project_name = state.projectName;
      payload.from = state.projectFrom;
      payload.to = state.projectFrom === "cpp" ? "rust" : "cpp";
      payload.files = state.projectFiles;
    } else {
      payload.code = code;
      payload.from = state.from;
      payload.to = state.to;
    }
    try {
      const data = await apiPost("/api/diff", payload);
      if (!data.ok) {
        toast(data.error || t("status_err"), "err");
        return;
      }
      if (diffAQuality && data.left_quality) {
        diffAQuality.textContent = `${data.left_quality.grade} (${data.left_quality.score}/100)`;
      }
      if (diffBQuality && data.right_quality) {
        diffBQuality.textContent = `${data.right_quality.grade} (${data.right_quality.score}/100)`;
      }
      if (diffSummaryChip && data.stats) {
        diffSummaryChip.innerHTML = `<span class="diff-stat-add">+${data.stats.added}</span> / <span class="diff-stat-del">-${data.stats.removed}</span>`;
        if (diffInfoNote) {
          if ((data.stats.added || 0) === 0 && (data.stats.removed || 0) === 0) {
            diffInfoNote.textContent = t("diff_identical_note");
            diffInfoNote.classList.remove("hidden");
          } else {
            diffInfoNote.classList.add("hidden");
          }
        }
      }
      lastDiffLines = data.diff_lines || [];
      renderDiffTable(lastDiffLines);
    } catch (_) {
      toast(t("status_conn_err"), "err");
    }
  }

  runDiffBtn?.addEventListener("click", runDiff);
  diffOnlyChanges?.addEventListener("change", () => renderDiffTable(lastDiffLines));
  [diffACppStd, diffANaming, diffAStrict, diffAExc, diffBCppStd, diffBNaming, diffBStrict, diffBExc].forEach((el) => {
    el?.addEventListener("change", () => {
      lastDiffTargetLang = getCurrentDiffTargetLang();
      runDiff();
    });
  });
  document.querySelectorAll(".diff-preset-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      lastDiffTargetLang = getCurrentDiffTargetLang();
      const p = btn.dataset.preset;
      if (diffAExc) diffAExc.checked = false;
      if (diffBExc) diffBExc.checked = false;
      if (p === "cppstd") {
        if (diffACppStd) diffACppStd.value = "c++17";
        if (diffBCppStd) diffBCppStd.value = "c++23";
        if (diffANaming) diffANaming.value = "preserve";
        if (diffBNaming) diffBNaming.value = "preserve";
        if (diffAStrict) diffAStrict.checked = false;
        if (diffBStrict) diffBStrict.checked = false;
      } else if (p === "strict") {
        if (diffACppStd) diffACppStd.value = "c++20";
        if (diffBCppStd) diffBCppStd.value = "c++20";
        if (diffANaming) diffANaming.value = "preserve";
        if (diffBNaming) diffBNaming.value = "preserve";
        if (diffAStrict) diffAStrict.checked = false;
        if (diffBStrict) diffBStrict.checked = true;
      } else if (p === "naming") {
        if (diffACppStd) diffACppStd.value = "c++20";
        if (diffBCppStd) diffBCppStd.value = "c++20";
        if (diffANaming) diffANaming.value = "preserve";
        if (diffBNaming) diffBNaming.value = "idiomatic";
        if (diffAStrict) diffAStrict.checked = false;
        if (diffBStrict) diffBStrict.checked = false;
      } else if (p === "exceptions") {
        if (diffACppStd) diffACppStd.value = "c++20";
        if (diffBCppStd) diffBCppStd.value = "c++20";
        if (diffANaming) diffANaming.value = "preserve";
        if (diffBNaming) diffBNaming.value = "preserve";
        if (diffAStrict) diffAStrict.checked = false;
        if (diffBStrict) diffBStrict.checked = false;
        if (diffAExc) diffAExc.checked = false;
        if (diffBExc) diffBExc.checked = true;
      }
      runDiff();
    });
  });

  // --- Audit View ---
  const auditPathInput = document.getElementById("audit-path-input");
  const auditPickBtn = document.getElementById("audit-pick-btn");
  const auditRunBtn = document.getElementById("audit-run-btn");
  const auditEditorBtn = document.getElementById("audit-editor-btn");
  const auditKpis = document.getElementById("audit-kpis");
  const auditKpiFiles = document.getElementById("audit-kpi-files");
  const auditKpiScore = document.getElementById("audit-kpi-score");
  const auditKpiDiff = document.getElementById("audit-kpi-diff");
  const auditKpiRisk = document.getElementById("audit-kpi-risk");
  const auditTbody = document.getElementById("audit-tbody");

  function diffLabel(d) {
    if (d === "low") return t("diff_low");
    if (d === "medium") return t("diff_medium");
    return t("diff_high");
  }

  function renderAuditReport(rep) {
    if (!auditKpis || !auditTbody) return;
    auditKpis.classList.remove("hidden");
    auditKpiFiles.textContent = String(rep.total_files || 0);
    auditKpiScore.textContent = `${rep.avg_score ?? 0}/100`;
    auditKpiDiff.textContent = diffLabel(rep.overall_difficulty || "low");
    auditKpiRisk.textContent = String(rep.high_risk_files || 0);

    auditTbody.innerHTML = "";
    const files = rep.files || [];
    if (files.length === 0) {
      const tr = document.createElement("tr");
      tr.innerHTML = `<td colspan="5" class="empty-row">${escapeHtml(t("audit_empty"))}</td>`;
      auditTbody.appendChild(tr);
      return;
    }
    for (const f of files) {
      const tr = document.createElement("tr");
      const issues = f.issues || [];
      const scoreClass = f.score >= 80 ? "low" : f.score >= 55 ? "medium" : "high";
      const issuesHtml = issues.length === 0
        ? `<span class="audit-clean">${escapeHtml(t("audit_clean"))}</span>`
        : `<ul class="audit-issues-list">${issues
            .map((iss) => {
              const msg = state.uiLang === "tr" ? iss.message_tr : iss.message_en;
              return `<li><span class="audit-sev ${escapeHtml(iss.severity)}">L${iss.line}</span> ${escapeHtml(msg)}</li>`;
            })
            .join("")}</ul>`;
      tr.innerHTML = `
        <td class="mono">${escapeHtml(f.path)}</td>
        <td>${escapeHtml(f.language)}</td>
        <td>
          <div class="score-meter">
            <div class="score-bar-track"><div class="score-bar-fill ${scoreClass}" style="width:${f.score}%"></div></div>
            <span class="mono">${f.score}</span>
          </div>
        </td>
        <td><span class="diff-pill diff-${escapeHtml(f.difficulty)}">${escapeHtml(diffLabel(f.difficulty))}</span></td>
        <td>${issuesHtml}</td>
      `;
      auditTbody.appendChild(tr);
    }
  }

  async function runAudit(payload) {
    try {
      const data = await apiPost("/api/audit", payload);
      if (!data.ok) {
        toast(`${t("audit_err")}: ${data.error || ""}`, "err");
        return;
      }
      renderAuditReport(data);
    } catch (e) {
      toast(`${t("audit_err")}: ${String(e)}`, "err");
    }
  }

  document.querySelectorAll(".audit-preset-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      if (auditPathInput) auditPathInput.value = btn.dataset.path || "";
      runAudit({ path: btn.dataset.path || "" });
    });
  });

  async function openAuditFolderPicker() {
    if (folderPickerBusy) return;
    folderPickerBusy = true;
    try {
      const initial = auditPathInput ? auditPathInput.value.trim() : "";
      const data = await pickFolderNativeOrApi(t("batch_pick_in_title"), initial);
      if (!data.ok) {
        toast(data.error || t("batch_pick_err"), "err");
        return;
      }
      if (!data.cancelled && data.path && auditPathInput) {
        auditPathInput.value = data.path;
        runAudit({ path: data.path });
      }
    } catch (e) {
      toast(t("batch_pick_err"), "err");
    } finally {
      folderPickerBusy = false;
    }
  }

  if (auditPickBtn) {
    auditPickBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      openAuditFolderPicker();
    });
  }

  if (auditPathInput) {
    auditPathInput.title = t("batch_pick_hint");
    auditPathInput.addEventListener("click", openAuditFolderPicker);
    auditPathInput.addEventListener("keydown", (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        const p = auditPathInput.value.trim();
        if (p) runAudit({ path: p });
      }
    });
  }

  if (auditRunBtn) {
    auditRunBtn.addEventListener("click", () => {
      const p = auditPathInput ? auditPathInput.value.trim() : "";
      if (p) runAudit({ path: p });
    });
  }

  if (auditEditorBtn) {
    auditEditorBtn.addEventListener("click", () => {
      if (state.mode === "project" && state.projectFiles.length > 0) {
        runAudit({ project_name: state.projectName, files: state.projectFiles });
      } else {
        runAudit({ code: srcEditor.value || "", from: state.from });
      }
    });
  }

  // --- Benchmark & Example Explorer ---
  const benchSearchInput = document.getElementById("bench-search-input");
  const benchCatPills = document.getElementById("bench-cat-pills");
  const benchExampleList = document.getElementById("bench-example-list");
  const benchCurrentBtn = document.getElementById("bench-current-btn");
  const benchStatusPill = document.getElementById("bench-status-pill");
  const benchEmptyCard = document.getElementById("bench-empty-card");
  const benchChartsWrap = document.getElementById("bench-charts-wrap");
  const benchSummaryBar = document.getElementById("bench-summary-bar");
  const benchSvgGrid = document.getElementById("bench-svg-grid");
  const benchErrorBox = document.getElementById("bench-error-box");
  const benchHistoryWrap = document.getElementById("bench-history-wrap");
  const benchHistoryTbody = document.getElementById("bench-history-tbody");

  function renderBenchExplorer() {
    if (!benchCatPills || !benchExampleList) return;
    const cats = state.exampleCategories || [];
    benchCatPills.innerHTML = "";
    const allPill = document.createElement("button");
    allPill.type = "button";
    allPill.className = `bench-cat-pill${state.benchCategory === "all" ? " active" : ""}`;
    allPill.textContent = t("bench_cat_all");
    allPill.addEventListener("click", () => {
      state.benchCategory = "all";
      renderBenchExplorer();
    });
    benchCatPills.appendChild(allPill);

    for (const c of cats) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `bench-cat-pill${state.benchCategory === c.id ? " active" : ""}`;
      btn.textContent = state.uiLang === "tr" ? c.label_tr : c.label_en;
      btn.addEventListener("click", () => {
        state.benchCategory = c.id;
        renderBenchExplorer();
      });
      benchCatPills.appendChild(btn);
    }

    const query = (benchSearchInput && benchSearchInput.value || "").trim().toLowerCase();
    benchExampleList.innerHTML = "";
    for (const c of cats) {
      if (state.benchCategory !== "all" && state.benchCategory !== c.id) continue;
      for (const item of c.items || []) {
        if (query && !item.name.toLowerCase().includes(query) && !item.path.toLowerCase().includes(query)) {
          continue;
        }
        const row = document.createElement("div");
        row.className = "bench-ex-row";
        row.innerHTML = `
          <div class="bench-ex-info">
            <div class="bench-ex-name">${escapeHtml(item.name)}</div>
            <div class="bench-ex-meta">${escapeHtml(item.from.toUpperCase())} → ${escapeHtml(item.to.toUpperCase())}${item.kind === "project" ? " · Multi" : ""}</div>
          </div>
          <div class="bench-ex-actions">
            <button type="button" class="btn-mini bench-load-btn">${escapeHtml(t("bench_btn_load"))}</button>
            <button type="button" class="btn-mini btn-accent bench-go-btn">${escapeHtml(t("bench_btn_run"))}</button>
          </div>
        `;
        row.querySelector(".bench-load-btn").addEventListener("click", async () => {
          if (item.kind === "project") {
            await loadProjectExampleByPath(item.path);
          } else {
            await loadExampleByPath(item.path);
          }
          switchView("transpiler");
        });
        row.querySelector(".bench-go-btn").addEventListener("click", () => {
          runBenchmarkRequest({ path: item.path, kind: item.kind, cpp_std: state.cppStd });
        });
        benchExampleList.appendChild(row);
      }
    }
  }

  function buildSvgBarChart(title, cppVal, rustVal, unit, fmtFn) {
    const maxVal = Math.max(cppVal, rustVal, 1);
    const maxBarW = 210;
    const cppW = Math.max(8, Math.round((cppVal / maxVal) * maxBarW));
    const rustW = Math.max(8, Math.round((rustVal / maxVal) * maxBarW));
    let deltaText = "≈";
    if (cppVal > 0 && rustVal > 0 && cppVal !== rustVal) {
      const winner = rustVal < cppVal ? "Rust" : "C++";
      const ratio = (Math.max(cppVal, rustVal) / Math.min(cppVal, rustVal)).toFixed(1);
      deltaText = `${winner} ${ratio}×`;
    }
    return `
      <div class="bench-svg-card">
        <div class="bench-svg-head">
          <div class="bench-svg-title">${escapeHtml(title)}</div>
          <span class="bench-delta-pill">${escapeHtml(deltaText)}</span>
        </div>
        <svg viewBox="0 0 380 96" class="bench-svg" role="img" aria-label="${escapeHtml(title)}">
          <line x1="64" y1="8" x2="64" y2="84" class="svg-grid-line"></line>
          <line x1="134" y1="8" x2="134" y2="84" class="svg-grid-line"></line>
          <line x1="204" y1="8" x2="204" y2="84" class="svg-grid-line"></line>
          <line x1="274" y1="8" x2="274" y2="84" class="svg-grid-line"></line>

          <text x="4" y="30" class="svg-lbl">C++20</text>
          <rect x="64" y="16" width="${maxBarW}" height="18" rx="3" class="svg-track"></rect>
          <rect x="64" y="16" width="${cppW}" height="18" rx="3" class="svg-bar-cpp"></rect>
          <text x="${72 + cppW}" y="30" class="svg-val">${escapeHtml(fmtFn(cppVal, unit))}</text>

          <text x="4" y="68" class="svg-lbl">Rust</text>
          <rect x="64" y="54" width="${maxBarW}" height="18" rx="3" class="svg-track"></rect>
          <rect x="64" y="54" width="${rustW}" height="18" rx="3" class="svg-bar-rust"></rect>
          <text x="${72 + rustW}" y="68" class="svg-val">${escapeHtml(fmtFn(rustVal, unit))}</text>
        </svg>
      </div>
    `;
  }

  function renderBenchmarkResult(d) {
    if (!benchChartsWrap || !benchSvgGrid) return;
    if (benchEmptyCard) benchEmptyCard.classList.add("hidden");
    benchChartsWrap.classList.remove("hidden");

    if (benchStatusPill) {
      benchStatusPill.classList.remove("hidden", "pass", "fail");
      benchStatusPill.classList.add(d.verified ? "pass" : "fail");
      benchStatusPill.textContent = d.verified ? t("bench_verified_ok") : t("bench_verified_fail");
    }
    if (benchSummaryBar) {
      benchSummaryBar.innerHTML = `
        <strong>${escapeHtml(d.name || "benchmark")}</strong>
        <span class="meta-chip">${escapeHtml((d.from || "").toUpperCase())} → ${escapeHtml((d.to || "").toUpperCase())}</span>
        <span class="meta-chip">${escapeHtml(t("bench_transpile_time", { us: d.transpile_us || 0 }))}</span>
      `;
    }

    const fmtNum = (v, unit) => `${v} ${unit}`;
    benchSvgGrid.innerHTML =
      buildSvgBarChart(t("bench_compile"), d.cpp_compile_ms || 0, d.rust_compile_ms || 0, "ms", fmtNum) +
      buildSvgBarChart(t("bench_runtime"), d.cpp_run_us || 0, d.rust_run_us || 0, "µs", fmtNum) +
      buildSvgBarChart(t("bench_size"), d.cpp_bin_kb || 0, d.rust_bin_kb || 0, "KB", fmtNum);

    if (benchErrorBox) {
      if (d.error) {
        benchErrorBox.textContent = d.error;
        benchErrorBox.classList.remove("hidden");
      } else {
        benchErrorBox.classList.add("hidden");
      }
    }

    state.benchHistory.unshift(d);
    if (state.benchHistory.length > 10) state.benchHistory.pop();
    if (benchHistoryWrap && benchHistoryTbody) {
      benchHistoryWrap.classList.remove("hidden");
      benchHistoryTbody.innerHTML = state.benchHistory
        .map(
          (h) => `
          <tr>
            <td class="mono">${escapeHtml(h.name)}</td>
            <td class="mono">${h.cpp_compile_ms}ms / ${h.cpp_run_us}µs / ${h.cpp_bin_kb}KB</td>
            <td class="mono">${h.rust_compile_ms}ms / ${h.rust_run_us}µs / ${h.rust_bin_kb}KB</td>
            <td><span class="status-pill ${h.verified ? "pass" : "fail"}">${escapeHtml(h.verified ? t("bench_verified_ok") : t("bench_verified_fail"))}</span></td>
          </tr>
        `
        )
        .join("");
    }
  }

  async function runBenchmarkRequest(payload) {
    if (benchStatusPill) {
      benchStatusPill.classList.remove("hidden", "pass", "fail");
      benchStatusPill.textContent = t("bench_running");
    }
    try {
      const data = await apiPost("/api/benchmark", payload);
      if (!data.ok) {
        toast(data.error || "Benchmark failed", "err");
        if (benchStatusPill) {
          benchStatusPill.classList.add("fail");
          benchStatusPill.textContent = t("bench_verified_fail");
        }
        return;
      }
      renderBenchmarkResult(data);
    } catch (e) {
      toast(String(e), "err");
    }
  }

  if (benchSearchInput) {
    benchSearchInput.addEventListener("input", renderBenchExplorer);
  }
  if (benchCurrentBtn) {
    benchCurrentBtn.addEventListener("click", () => {
      const code = srcEditor.value || "";
      if (!code.trim()) {
        toast(t("verify_enter_code"), "err");
        return;
      }
      runBenchmarkRequest({
        code,
        from: state.from,
        to: state.to,
        cpp_std: state.cppStd,
      });
    });
  }

  // --- Command Palette (⌘K) & Global Shortcuts ---
  const cmdPaletteTrigger = document.getElementById("cmd-palette-trigger");
  const topbarCmdPill = document.getElementById("topbar-cmd-pill");
  const cmdPaletteBackdrop = document.getElementById("cmd-palette-backdrop");
  const cmdPaletteInput = document.getElementById("cmd-palette-input");
  const cmdPaletteList = document.getElementById("cmd-palette-list");
  let cmdSelectedIdx = 0;
  let cmdFilteredItems = [];

  function buildCommandItems() {
    const items = [
      { cat: t("cmd_cat_view"), label: `${t("nav_transpiler")} (⌘1)`, run: () => switchView("transpiler") },
      { cat: t("cmd_cat_view"), label: `${t("nav_ir")} (⌘2)`, run: () => switchView("ir") },
      { cat: t("cmd_cat_view"), label: `${t("nav_graph")} (⌘3)`, run: () => switchView("graph") },
      { cat: t("cmd_cat_view"), label: `${t("nav_diff")} (⌘4)`, run: () => switchView("diff") },
      { cat: t("cmd_cat_view"), label: `${t("nav_audit")} (⌘5)`, run: () => switchView("audit") },
      { cat: t("cmd_cat_view"), label: `${t("nav_benchmark")} (⌘6)`, run: () => switchView("benchmark") },
      { cat: t("cmd_cat_view"), label: `${t("nav_batch")} (⌘7)`, run: () => switchView("batch") },
      { cat: t("cmd_cat_action"), label: t("btn_transpile"), run: () => { switchView("transpiler"); runTranspile(); } },
      { cat: t("cmd_cat_action"), label: t("btn_verify"), run: () => { switchView("transpiler"); runVerify(); } },
      { cat: t("cmd_cat_action"), label: t("swap_title"), run: () => { if (state.mode === "project") projectSwapBtn.click(); else swapBtn.click(); } },
      { cat: t("cmd_cat_action"), label: t("cmd_toggle_explain"), run: () => { if (explainToggle) { explainToggle.checked = !explainToggle.checked; explainToggle.dispatchEvent(new Event("change")); } } },
      { cat: t("cmd_cat_action"), label: t("cmd_toggle_live"), run: () => { liveToggle.checked = !liveToggle.checked; liveToggle.dispatchEvent(new Event("change")); } },
      { cat: t("cmd_cat_action"), label: t("cmd_toggle_theme"), run: () => themeToggle.click() },
      { cat: t("cmd_cat_action"), label: t("cmd_toggle_lang"), run: () => applyUiLanguage(state.uiLang === "en" ? "tr" : "en") },
      { cat: t("cmd_cat_action"), label: t("cmd_open_settings"), run: () => settingsDrawer.classList.remove("hidden") },
      { cat: t("cmd_cat_action"), label: t("btn_check_update"), run: () => checkForUpdates({ silent: false }) },
    ];
    for (const ex of state.examples || []) {
      items.push({
        cat: t("cmd_cat_example"),
        label: `${ex.name} (${ex.from.toUpperCase()} → ${ex.to.toUpperCase()})`,
        run: () => { switchView("transpiler"); loadExampleByPath(ex.path); },
      });
    }
    for (const p of state.projectExamples || []) {
      items.push({
        cat: t("cmd_cat_example"),
        label: `${p.name} (${t("multi_file_tag")})`,
        run: () => { switchView("transpiler"); loadProjectExampleByPath(p.path); },
      });
    }
    return items;
  }

  function renderCmdPaletteList() {
    if (!cmdPaletteList) return;
    const q = (cmdPaletteInput?.value || "").trim().toLowerCase();
    const all = buildCommandItems();
    cmdFilteredItems = q
      ? all.filter((it) => it.label.toLowerCase().includes(q) || it.cat.toLowerCase().includes(q))
      : all;
    cmdSelectedIdx = Math.max(0, Math.min(cmdSelectedIdx, cmdFilteredItems.length - 1));
    cmdPaletteList.innerHTML = "";
    cmdFilteredItems.forEach((it, idx) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `cmd-item${idx === cmdSelectedIdx ? " selected" : ""}`;
      btn.innerHTML = `<span>${escapeHtml(it.label)}</span><span class="cmd-item-cat">${escapeHtml(it.cat)}</span>`;
      btn.addEventListener("click", () => {
        closeCmdPalette();
        it.run();
      });
      cmdPaletteList.appendChild(btn);
    });
  }

  function openCmdPalette() {
    if (!cmdPaletteBackdrop || !cmdPaletteInput) return;
    cmdPaletteInput.value = "";
    cmdSelectedIdx = 0;
    renderCmdPaletteList();
    openDialogModal(cmdPaletteBackdrop);
    setTimeout(() => cmdPaletteInput.focus(), 20);
  }

  function closeCmdPalette() {
    closeTopLayer(cmdPaletteBackdrop);
  }

  function toggleSidebar() {
    if (!appShell) return;
    const collapsed = appShell.classList.toggle("sidebar-collapsed");
    localStorage.setItem("oxide_sidebar_collapsed", String(collapsed));
  }

  if (localStorage.getItem("oxide_sidebar_collapsed") === "true" && appShell) {
    appShell.classList.add("sidebar-collapsed");
  }
  sidebarToggleBtn?.addEventListener("click", toggleSidebar);

  cmdPaletteTrigger?.addEventListener("click", openCmdPalette);
  topbarCmdPill?.addEventListener("click", openCmdPalette);
  bindDialogLightDismiss(cmdPaletteBackdrop, closeCmdPalette);
  cmdPaletteInput?.addEventListener("input", () => {
    cmdSelectedIdx = 0;
    renderCmdPaletteList();
  });
  cmdPaletteInput?.addEventListener("keydown", (e) => {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      if (cmdFilteredItems.length > 0) {
        cmdSelectedIdx = (cmdSelectedIdx + 1) % cmdFilteredItems.length;
        renderCmdPaletteList();
      }
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (cmdFilteredItems.length > 0) {
        cmdSelectedIdx = (cmdSelectedIdx - 1 + cmdFilteredItems.length) % cmdFilteredItems.length;
        renderCmdPaletteList();
      }
    } else if (e.key === "Enter") {
      e.preventDefault();
      const item = cmdFilteredItems[cmdSelectedIdx];
      if (item) {
        closeCmdPalette();
        item.run();
      }
    } else if (e.key === "Escape") {
      closeCmdPalette();
    }
  });

  window.addEventListener("keydown", (e) => {
    const mod = e.metaKey || e.ctrlKey;
    const keyLower = (e.key || "").toLowerCase();

    if (mod && (keyLower === "k" || e.code === "KeyK")) {
      e.preventDefault();
      e.stopPropagation();
      if (cmdPaletteBackdrop?.open) closeCmdPalette();
      else openCmdPalette();
      return;
    }
    if (mod && (keyLower === "b" || e.code === "KeyB")) {
      const activeEl = document.activeElement;
      if (activeEl !== srcEditor && activeEl !== cmdPaletteInput && activeEl !== newFileNameInput && activeEl !== auditPathInput) {
        e.preventDefault();
        e.stopPropagation();
        toggleSidebar();
        return;
      }
    }
    if (mod && (e.key === "," || e.code === "Comma")) {
      e.preventDefault();
      e.stopPropagation();
      settingsDrawer.classList.toggle("hidden");
      return;
    }
    if (mod && (e.key === "Enter" || e.code === "Enter")) {
      const activeEl = document.activeElement;
      if (activeEl === cmdPaletteInput || activeEl === newFileNameInput || activeEl === auditPathInput) {
        return;
      }
      e.preventDefault();
      e.stopPropagation();
      if (e.shiftKey) runVerify();
      else runTranspile();
      return;
    }
    if (mod || e.altKey) {
      const digitMatch = (e.code || "").match(/^Digit([1-7])$/);
      const digit = ["1", "2", "3", "4", "5", "6", "7"].includes(e.key)
        ? e.key
        : (digitMatch ? digitMatch[1] : null);
      if (digit) {
        const viewKeys = ["transpiler", "ir", "graph", "diff", "audit", "benchmark", "batch"];
        const idx = parseInt(digit, 10) - 1;
        if (viewKeys[idx]) {
          e.preventDefault();
          e.stopPropagation();
          switchView(viewKeys[idx]);
          return;
        }
      }
    }
    if (e.key === "Escape") {
      if (cmdPaletteBackdrop?.open) closeCmdPalette();
      else if (newFileModalBackdrop?.open) closeNewFileModal();
      else if (!settingsDrawer.classList.contains("hidden")) settingsDrawer.classList.add("hidden");
      else if (!qualityPopover.classList.contains("hidden")) qualityPopover.classList.add("hidden");
      else if (explainPopover && !explainPopover.classList.contains("hidden")) explainPopover.classList.add("hidden");
      else if (updateModalBackdrop?.open) closeUpdateModal();
    }
  }, { capture: true });

  // Init
  applyUiLanguage(state.uiLang);
  loadExamples();
  const projectExamplesPromise = loadProjectExamples();
  fetch("/api/health")
    .then((r) => r.json())
    .then((d) => {
      if (d && d.version) {
        appVersionChip.textContent = `v${d.version}`;
        if (sidebarVersionLabel) sidebarVersionLabel.textContent = `v${d.version}`;
      }
    })
    .catch(() => {});
  fetch("/api/config")
    .then((r) => r.json())
    .then((d) => {
      if (d && d.ok && d.found && d.config) {
        if (!localStorage.getItem("oxide_cpp_std") && d.config.cpp_std) {
          state.cppStd = d.config.cpp_std;
          settingCppStd.value = state.cppStd;
        }
        if (!localStorage.getItem("oxide_naming_style") && d.config.naming_style) {
          state.namingStyle = d.config.naming_style;
          if (settingNamingStyle) settingNamingStyle.value = state.namingStyle;
        }
        if (localStorage.getItem("oxide_strict_safe") === null && typeof d.config.strict_safe_rust === "boolean") {
          state.strictSafe = d.config.strict_safe_rust;
          settingStrictSafe.checked = state.strictSafe;
        }
      }
    })
    .catch(() => {});
  setTimeout(() => {
    checkForUpdates({ silent: true });
  }, 800);
})();

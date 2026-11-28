(() => {
  "use strict";

  const state = {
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
  };

  // DOM refs
  const navTabs = document.querySelectorAll(".nav-tab");
  const navIndicator = document.getElementById("nav-indicator");
  const views = document.querySelectorAll(".view");
  const themeToggle = document.getElementById("theme-toggle");
  const liveToggle = document.getElementById("live-mode-toggle");

  const modeSingleBtn = document.getElementById("mode-single-btn");
  const modeProjectBtn = document.getElementById("mode-project-btn");
  const singleControls = document.getElementById("single-controls");
  const projectControls = document.getElementById("project-controls");
  const projectExampleSelect = document.getElementById("project-example-select");
  const multiFileUpload = document.getElementById("multi-file-upload");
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
  const copyBtn = document.getElementById("copy-btn");
  const downloadBtn = document.getElementById("download-btn");

  const dropZone = document.getElementById("drop-zone");
  const verifyDrawer = document.getElementById("verify-drawer");
  const verifyProgress = document.getElementById("verify-progress");
  const verifyStatusPill = document.getElementById("verify-status-pill");
  const verifyTimes = document.getElementById("verify-times");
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
    return str
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
  }

  const CPP_KW = new Set([
    "int","long","short","char","bool","float","double","void","unsigned","signed","auto",
    "const","constexpr","static","struct","class","enum","public","private","protected",
    "if","else","for","while","do","switch","case","default","break","continue","return",
    "true","false","nullptr","using","namespace","this","static_cast","include"
  ]);
  const RUST_KW = new Set([
    "fn","let","mut","const","struct","enum","impl","pub","use","mod","if","else","while",
    "for","in","loop","match","return","break","continue","as","true","false","self","Self",
    "Some","None","ref"
  ]);
  const TYPES = new Set([
    "i8","i16","i32","i64","isize","u8","u16","u32","u64","usize","f32","f64",
    "String","str","Vec","HashMap","BTreeMap","Option","size_t","int32_t","int64_t",
    "uint32_t","uint64_t","std","string","vector","unordered_map","map","optional"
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

  function renderSource() {
    const code = srcEditor.value;
    srcHighlightCode.innerHTML = highlightCode(code, state.from);
    const lines = updateGutter(srcGutter, code);
    srcMeta.textContent = `${lines} satır · ${code.length} krk`;
  }

  function renderTarget(code) {
    state.lastResultCode = code;
    dstHighlightCode.innerHTML = highlightCode(code, state.to);
    const lines = updateGutter(dstGutter, code);
    dstMeta.textContent = `${lines} satır · ${code.length} krk`;
  }

  function syncLangUI() {
    const isCpp = state.from === "cpp";
    fromBadge.textContent = isCpp ? "C++" : "Rust";
    fromBadge.className = `lang-badge ${state.from}`;
    toBadge.textContent = state.to === "cpp" ? "C++20" : "Rust";
    toBadge.className = `lang-badge ${state.to}`;

    srcDot.className = `dot ${state.from}`;
    dstDot.className = `dot ${state.to}`;
    srcPaneLabel.textContent = `Kaynak Kod (${isCpp ? "C++" : "Rust"})`;
    dstPaneLabel.textContent = `Çevrilen Kod (${state.to === "cpp" ? "C++20" : "Rust"})`;
    irLangChip.textContent = `Kaynak: ${isCpp ? "C++" : "Rust"}`;
    renderSource();
  }

  // --- Navigation Tabs ---
  function moveNavIndicator(activeTab) {
    if (!activeTab) return;
    navIndicator.style.width = `${activeTab.offsetWidth}px`;
    navIndicator.style.transform = `translateX(${activeTab.offsetLeft - 3}px)`;
  }

  navTabs.forEach((tab) => {
    tab.addEventListener("click", () => {
      const target = tab.dataset.view;
      state.activeView = target;
      navTabs.forEach((t) => {
        t.classList.toggle("active", t === tab);
        t.setAttribute("aria-selected", t === tab ? "true" : "false");
      });
      moveNavIndicator(tab);
      views.forEach((v) => v.classList.toggle("active", v.id === `view-${target}`));
      if (target === "ir") {
        runDumpIr();
      }
    });
  });
  window.addEventListener("resize", () => {
    const active = document.querySelector(".nav-tab.active");
    moveNavIndicator(active);
  });

  // --- Theme ---
  const savedTheme = localStorage.getItem("oxide_theme") || "dark";
  document.documentElement.setAttribute("data-theme", savedTheme);
  themeToggle.addEventListener("click", () => {
    const cur = document.documentElement.getAttribute("data-theme");
    const next = cur === "dark" ? "light" : "dark";
    document.documentElement.setAttribute("data-theme", next);
    localStorage.setItem("oxide_theme", next);
  });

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
      transpileStatus.textContent = "Hazır";
      transpileStatus.classList.remove("err");
      return;
    }
    if (state.abortCtrl) state.abortCtrl.abort();
    state.abortCtrl = new AbortController();

    try {
      const data = await apiPost(
        "/api/transpile",
        { code, from: state.from, to: state.to },
        state.abortCtrl.signal
      );
      if (data.ok) {
        renderTarget(data.code);
        statParse.textContent = `${data.stats.parse_us} µs`;
        statPass.textContent = `${data.stats.pass_us} µs`;
        statCodegen.textContent = `${data.stats.codegen_us} µs`;
        statTotal.textContent = `${data.stats.total_us} µs`;
        statItems.textContent = `${data.stats.ir_items}`;
        transpileStatus.textContent = "Çeviri başarılı";
        transpileStatus.classList.remove("err");
      } else {
        transpileStatus.textContent = data.error || "Çeviri hatası";
        transpileStatus.classList.add("err");
      }
    } catch (e) {
      if (e.name !== "AbortError") {
        transpileStatus.textContent = "Sunucu bağlantı hatası";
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
      toast("Doğrulamak için önce kod girin.", "err");
      return;
    }
    verifyDrawer.classList.remove("hidden");
    verifyProgress.classList.add("loading");
    verifyStatusPill.className = "status-pill";
    verifyStatusPill.textContent = "DERLENİYOR...";
    verifyTimes.textContent = "";
    stdoutGrid.classList.add("hidden");
    verifyErrorBox.classList.add("hidden");
    verifyBtn.disabled = true;

    try {
      const data = await apiPost("/api/verify", { code, from: state.from, to: state.to });
      verifyProgress.classList.remove("loading");
      verifyBtn.disabled = false;

      if (!data.ok) {
        verifyStatusPill.className = "status-pill fail";
        verifyStatusPill.textContent = "HATA ✕";
        verifyErrorBox.textContent = data.error || "Bilinmeyen hata";
        verifyErrorBox.classList.remove("hidden");
        return;
      }

      renderTarget(data.transpiled_code);
      const v = data.verify;
      verifyTimes.textContent = `Orijinal: ${v.orig_compile_ms}ms · Hedef: ${v.target_compile_ms}ms`;
      if (v.success) {
        verifyStatusPill.className = "status-pill pass";
        verifyStatusPill.textContent = "DOĞRULANDI ✓";
        origStdout.textContent = v.orig_stdout || "(boş çıktı)";
        targetStdout.textContent = v.target_stdout || "(boş çıktı)";
        stdoutGrid.classList.remove("hidden");
        toast("Derleme ve çıktı doğrulaması başarılı!");
      } else {
        verifyStatusPill.className = "status-pill fail";
        verifyStatusPill.textContent = "DOĞRULAMA BAŞARISIZ ✕";
        verifyErrorBox.textContent = v.error || "Çıktı uyuşmazlığı";
        verifyErrorBox.classList.remove("hidden");
      }
    } catch (e) {
      verifyProgress.classList.remove("loading");
      verifyBtn.disabled = false;
      verifyStatusPill.className = "status-pill fail";
      verifyStatusPill.textContent = "BAĞLANTI HATASI";
      verifyErrorBox.textContent = String(e);
      verifyErrorBox.classList.remove("hidden");
    }
  }

  async function runDumpIr() {
    const code = srcEditor.value;
    if (!code.trim()) {
      irOutput.textContent = "IR incelemek için Dönüştürücü sekmesine kod girin.";
      return;
    }
    try {
      const data = await apiPost("/api/dump-ir", { code, from: state.from });
      irOutput.textContent = data.ok ? data.ir : `Hata: ${data.error}`;
    } catch (e) {
      irOutput.textContent = `Bağlantı hatası: ${e}`;
    }
  }

  async function loadExamples() {
    try {
      const res = await fetch("/api/examples");
      const data = await res.json();
      if (!data.ok) return;
      state.examples = data.examples || [];

      const cppGroup = document.createElement("optgroup");
      cppGroup.label = "C++ → Rust Örnekleri";
      const rsGroup = document.createElement("optgroup");
      rsGroup.label = "Rust → C++20 Örnekleri";

      for (const ex of state.examples) {
        const opt = document.createElement("option");
        opt.value = ex.path;
        opt.textContent = `${ex.name} (${ex.from.toUpperCase()} → ${ex.to.toUpperCase()})`;
        if (ex.from === "cpp") cppGroup.appendChild(opt);
        else rsGroup.appendChild(opt);
      }
      exampleSelect.appendChild(cppGroup);
      exampleSelect.appendChild(rsGroup);

      // Load first example automatically on startup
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
        toast(data.error || "Örnek yüklenemedi", "err");
        return;
      }
      state.from = data.from;
      state.to = data.to;
      srcEditor.value = data.code;
      exampleSelect.value = path;
      syncLangUI();
      verifyDrawer.classList.add("hidden");
      await runTranspile();
    } catch (e) {
      toast("Örnek yüklenirken hata oluştu", "err");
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
    }
    renderSource();
    syncSourceScroll();
    if (state.liveMode) {
      clearTimeout(state.debounceTimer);
      state.debounceTimer = setTimeout(runTranspile, 120);
    }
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
    } else if ((e.metaKey || e.ctrlKey) && e.key === "Enter") {
      e.preventDefault();
      if (e.shiftKey) runVerify();
      else runTranspile();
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
    if (ext === "rs") {
      state.from = "rust";
      state.to = "cpp";
    } else if (["cpp", "cc", "cxx", "hpp", "h"].includes(ext)) {
      state.from = "cpp";
      state.to = "rust";
    }
    srcEditor.value = text;
    syncLangUI();
    runTranspile();
    toast(`${file.name} yüklendi`);
  }

  // Drag & Drop (supports single file, multi-file, and directories)
  function isSupportedCppPath(name) {
    const ext = name.split(".").pop().toLowerCase();
    return ["h", "hpp", "hh", "hxx", "cpp", "cc", "cxx", "c"].includes(ext);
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

  copyBtn.addEventListener("click", async () => {
    if (!state.lastResultCode) return;
    await copyTextSafe(state.lastResultCode);
    toast("Çevrilen kod panoya kopyalandı");
  });

  downloadBtn.addEventListener("click", () => {
    if (!state.lastResultCode) return;
    const ext = state.to === "cpp" ? "cpp" : "rs";
    const filename = `oxide_output.${ext}`;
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
    toast("IR çıktısı panoya kopyalandı");
  });

  // --- Batch View ---
  document.querySelectorAll(".preset-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      batchIn.value = btn.dataset.in;
      batchOut.value = btn.dataset.out;
      batchTo.value = btn.dataset.to;
    });
  });

  runBatchBtn.addEventListener("click", async () => {
    runBatchBtn.disabled = true;
    runBatchBtn.textContent = "Çalıştırılıyor...";
    try {
      const data = await apiPost("/api/batch", {
        input_dir: batchIn.value.trim(),
        output_dir: batchOut.value.trim(),
        to: batchTo.value,
        verify: batchVerify.checked,
      });
      runBatchBtn.disabled = false;
      runBatchBtn.textContent = "Toplu Çalıştır";

      if (!data.ok) {
        toast(data.error || "Toplu çeviri hatası", "err");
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
        const pillText = r.ok ? (r.verified ? "DOĞRULANDI ✓" : "ÇEVRİLDİ ✓") : "HATA ✕";
        const compileStr = r.verified
          ? `${r.orig_compile_ms}ms / ${r.target_compile_ms}ms`
          : "—";
        tr.innerHTML = `
          <td><code>${escapeHtml(r.input_file)}</code></td>
          <td><code>${escapeHtml(r.output_file)}</code></td>
          <td><span class="status-pill ${pillClass}">${pillText}</span></td>
          <td><code>${r.transpile_us} µs</code></td>
          <td><code>${compileStr}</code></td>
        `;
        tr.addEventListener("click", () => {
          const fullPath = `${batchIn.value.replace(/\/$/, "")}/${r.input_file}`;
          loadExampleByPath(fullPath);
          navTabs[0].click();
        });
        batchTbody.appendChild(tr);
      }
      toast(`Toplu işlem tamamlandı: ${data.passed}/${data.total} başarılı`);
    } catch (e) {
      runBatchBtn.disabled = false;
      runBatchBtn.textContent = "Toplu Çalıştır";
      toast("Toplu işlem sırasında bağlantı hatası", "err");
    }
  });

  // --- Multi-File Project Mode ---
  function setMode(mode) {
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
      state.from = "cpp";
      state.to = "rust";
      syncLangUI();
      if (state.projectFiles.length === 0 && state.projectExamples.length > 0) {
        loadProjectExampleByPath(state.projectExamples[0].path);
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
      syncLangUI();
      runTranspile();
    }
  }

  modeSingleBtn.addEventListener("click", () => setMode("single"));
  modeProjectBtn.addEventListener("click", () => setMode("project"));

  function loadProjectFiles(files, name = "cpp_project") {
    const filtered = files.filter((f) => isSupportedCppPath(f.path));
    if (filtered.length === 0) {
      toast("Desteklenen .h/.hpp/.cpp dosyası bulunamadı", "err");
      return;
    }
    state.projectName = name;
    state.projectFiles = filtered.sort((a, b) => a.path.localeCompare(b.path));
    const mainFile = state.projectFiles.find((f) => f.path.endsWith("main.cpp"));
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
    state.from = "cpp";
    state.to = "rust";
    syncLangUI();
    renderProjectFileList();
    selectInputFile(state.activeInputPath);
    runProjectTranspile();
    toast(`${state.projectFiles.length} dosya yüklendi`);
  }

  function selectInputFile(path) {
    state.activeInputPath = path;
    const f = state.projectFiles.find((x) => x.path === path);
    srcEditor.value = f ? f.content : "";
    srcPaneLabel.textContent = f ? `Kaynak: ${f.path}` : "Kaynak Kod (C++)";
    renderSource();
    renderProjectFileList();
  }

  function renderProjectFileList() {
    projectFileCount.textContent = String(state.projectFiles.length);
    projectFileList.innerHTML = "";
    for (const f of state.projectFiles) {
      const row = document.createElement("div");
      row.className = `file-item${f.path === state.activeInputPath ? " active" : ""}`;
      const isHeader = /\.(h|hpp|hh|hxx)$/i.test(f.path);
      const badgeClass = isHeader ? "h" : "cpp";
      const badgeLabel = isHeader ? "H" : "CPP";
      row.innerHTML = `
        <span class="file-badge ${badgeClass}">${badgeLabel}</span>
        <span class="file-name" title="${escapeHtml(f.path)}">${escapeHtml(f.path)}</span>
        <button class="file-del-btn" title="Dosyayı Kaldır">&times;</button>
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
    dstPaneLabel.textContent = f ? `Çıktı: ${f.path}` : "Çevrilen Kod (Rust)";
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
      <div class="analysis-chip"><span>Modüller</span><strong>${modCount}</strong></div>
      <div class="analysis-chip"><span>Header Guard</span><strong>${guardCount}</strong></div>
      <div class="analysis-chip"><span>Forward Decl</span><strong>${fdeclCount}</strong></div>
      <div class="analysis-chip ${cycCount > 0 ? "ok" : ""}"><span>Döngüsel Bağ</span><strong>${cycCount > 0 ? `${cycCount} çözüldü` : "0"}</strong></div>
    `;
  }

  async function loadProjectExamples() {
    try {
      const res = await fetch("/api/project-examples");
      const data = await res.json();
      if (!data.ok) return;
      state.projectExamples = data.projects || [];
      for (const p of state.projectExamples) {
        const opt = document.createElement("option");
        opt.value = p.path;
        opt.textContent = `${p.name} (Çoklu Dosya)`;
        projectExampleSelect.appendChild(opt);
      }
    } catch (_) {}
  }

  async function loadProjectExampleByPath(path) {
    if (!path) return;
    try {
      const res = await fetch(`/api/project-example?path=${encodeURIComponent(path)}`);
      const data = await res.json();
      if (!data.ok) {
        toast(data.error || "Proje örneği yüklenemedi", "err");
        return;
      }
      projectExampleSelect.value = path;
      loadProjectFiles(data.files || [], data.name || "cpp_project");
    } catch (_) {
      toast("Proje örneği yüklenirken hata oluştu", "err");
    }
  }

  async function runProjectTranspile() {
    if (state.projectFiles.length === 0) {
      state.projectOutputFiles = [];
      state.activeOutputPath = null;
      renderProjectOutputTabs();
      renderTarget("");
      transpileStatus.textContent = "Hazır";
      return;
    }
    if (state.abortCtrl) state.abortCtrl.abort();
    state.abortCtrl = new AbortController();

    try {
      const data = await apiPost(
        "/api/transpile-project",
        { project_name: state.projectName, files: state.projectFiles },
        state.abortCtrl.signal
      );
      if (data.ok) {
        state.projectOutputFiles = data.files || [];
        state.projectAnalysis = data.analysis || null;
        if (
          !state.activeOutputPath ||
          !state.projectOutputFiles.some((f) => f.path === state.activeOutputPath)
        ) {
          const mainOut = state.projectOutputFiles.find((f) => f.path === "src/main.rs");
          state.activeOutputPath = mainOut
            ? mainOut.path
            : state.projectOutputFiles[0]?.path || null;
        }
        renderProjectOutputTabs();
        renderProjectAnalysis();
        selectOutputFile(state.activeOutputPath);
        statParse.textContent = "—";
        statPass.textContent = "—";
        statCodegen.textContent = "—";
        statTotal.textContent = `${data.total_us} µs`;
        statItems.textContent = `${state.projectOutputFiles.length} dosya`;
        transpileStatus.textContent = "Proje çevirisi başarılı";
        transpileStatus.classList.remove("err");
      } else {
        transpileStatus.textContent = data.error || "Proje çeviri hatası";
        transpileStatus.classList.add("err");
      }
    } catch (e) {
      if (e.name !== "AbortError") {
        transpileStatus.textContent = "Sunucu bağlantı hatası";
        transpileStatus.classList.add("err");
      }
    }
  }

  async function runProjectVerify() {
    if (state.projectFiles.length === 0) {
      toast("Doğrulamak için önce proje dosyaları yükleyin.", "err");
      return;
    }
    verifyDrawer.classList.remove("hidden");
    verifyProgress.classList.add("loading");
    verifyStatusPill.className = "status-pill";
    verifyStatusPill.textContent = "PROJE DERLENİYOR...";
    verifyTimes.textContent = "";
    stdoutGrid.classList.add("hidden");
    verifyErrorBox.classList.add("hidden");
    verifyBtn.disabled = true;

    try {
      const data = await apiPost("/api/verify-project", {
        project_name: state.projectName,
        files: state.projectFiles,
      });
      verifyProgress.classList.remove("loading");
      verifyBtn.disabled = false;

      if (!data.ok) {
        verifyStatusPill.className = "status-pill fail";
        verifyStatusPill.textContent = "HATA ✕";
        verifyErrorBox.textContent = data.error || "Bilinmeyen hata";
        verifyErrorBox.classList.remove("hidden");
        return;
      }

      state.projectOutputFiles = data.files || [];
      state.projectAnalysis = data.analysis || null;
      renderProjectOutputTabs();
      renderProjectAnalysis();
      if (state.activeOutputPath) selectOutputFile(state.activeOutputPath);

      const v = data.verify;
      verifyTimes.textContent = `C++20: ${v.orig_compile_ms}ms · Rust Crate: ${v.target_compile_ms}ms`;
      if (v.success) {
        verifyStatusPill.className = "status-pill pass";
        verifyStatusPill.textContent = "DOĞRULANDI ✓";
        origStdout.textContent = v.orig_stdout || "(boş çıktı)";
        targetStdout.textContent = v.target_stdout || "(boş çıktı)";
        stdoutGrid.classList.remove("hidden");
        toast("Çoklu dosya derleme ve çıktı doğrulaması başarılı!");
      } else {
        verifyStatusPill.className = "status-pill fail";
        verifyStatusPill.textContent = "DOĞRULAMA BAŞARISIZ ✕";
        verifyErrorBox.textContent = v.error || "Çıktı uyuşmazlığı";
        verifyErrorBox.classList.remove("hidden");
      }
    } catch (e) {
      verifyProgress.classList.remove("loading");
      verifyBtn.disabled = false;
      verifyStatusPill.className = "status-pill fail";
      verifyStatusPill.textContent = "BAĞLANTI HATASI";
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

  folderUpload.addEventListener("change", async (e) => {
    const files = Array.from(e.target.files || []);
    if (files.length === 0) return;
    const firstRel = files[0].webkitRelativePath || "";
    const folderName = firstRel.includes("/") ? firstRel.split("/")[0] : "cpp_project";
    const loaded = await Promise.all(
      files.map(async (f) => ({ path: f.webkitRelativePath || f.name, content: await f.text() }))
    );
    loadProjectFiles(loaded, folderName);
    folderUpload.value = "";
  });

  addProjectFileBtn.addEventListener("click", () => {
    const name = window.prompt("Yeni dosya adı (.h, .hpp veya .cpp):", "helper.h");
    if (!name || !name.trim()) return;
    const clean = name.trim().replace(/^\/+/, "");
    if (state.projectFiles.some((f) => f.path === clean)) {
      selectInputFile(clean);
      return;
    }
    state.projectFiles.push({ path: clean, content: "" });
    renderProjectFileList();
    selectInputFile(clean);
  });

  downloadZipBtn.addEventListener("click", async () => {
    if (state.projectOutputFiles.length === 0) {
      toast("İndirmek için önce projeyi çevirin", "err");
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
          toast(data.error || "ZIP oluşturulamadı", "err");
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
        toast("ZIP indirilemedi", "err");
        return;
      }
      const blob = await res.blob();
      const a = document.createElement("a");
      a.href = URL.createObjectURL(blob);
      a.download = `${state.projectName || "oxide_project"}.zip`;
      a.click();
      URL.revokeObjectURL(a.href);
      toast("Rust projesi ZIP olarak indirildi");
    } catch (_) {
      toast("ZIP indirme sırasında hata oluştu", "err");
    }
  });

  // Init
  moveNavIndicator(document.querySelector(".nav-tab.active"));
  syncLangUI();
  loadExamples();
  loadProjectExamples();
})();

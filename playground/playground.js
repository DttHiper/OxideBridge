(() => {
  "use strict";

  const PRESETS = {
    cpp_math: {
      from: "cpp",
      to: "rust",
      code: `#include <iostream>\n#include <vector>\n\nint sumSquares(const std::vector<int>& nums) {\n    int total = 0;\n    for (int x : nums) {\n        total += x * x;\n    }\n    return total;\n}\n\nint main() {\n    std::vector<int> v = {1, 2, 3, 4};\n    std::cout << sumSquares(v) << "\\n";\n    return 0;\n}\n`,
    },
    cpp_concurrency: {
      from: "cpp",
      to: "rust",
      code: `#include <iostream>\n#include <thread>\n#include <atomic>\n\nint main() {\n    std::atomic<int> counter(0);\n    std::thread t1([&]() {\n        for (int i = 0; i < 10; ++i) counter.fetch_add(1);\n    });\n    t1.join();\n    std::cout << counter.load() << "\\n";\n    return 0;\n}\n`,
    },
    rs_struct: {
      from: "rust",
      to: "cpp",
      code: `struct Point {\n    x: i32,\n    y: i32,\n}\n\nfn manhattan(p: Point) -> i32 {\n    p.x.abs() + p.y.abs()\n}\n\nfn main() {\n    let pt = Point { x: -3, y: 7 };\n    println!("{}", manhattan(pt));\n}\n`,
    },
  };

  let wasm = null;
  let fromLang = "cpp";
  let toLang = "rust";
  let uiLang = "en";

  const srcEl = document.getElementById("pg-src");
  const dstEl = document.getElementById("pg-dst");
  const wasmStatusEl = document.getElementById("wasm-status");
  const statusEl = document.getElementById("pg-status");
  const qualityEl = document.getElementById("pg-quality");
  const qfEl = document.getElementById("pg-qf");
  const srcLabelEl = document.getElementById("pg-src-label");
  const dstLabelEl = document.getElementById("pg-dst-label");
  const cppStdEl = document.getElementById("pg-cppstd");
  const namingEl = document.getElementById("pg-naming");
  const presetEl = document.getElementById("pg-preset");

  function callWasmJson(fnName, payload) {
    if (!wasm) return null;
    const enc = new TextEncoder();
    const dec = new TextDecoder();
    const bytes = enc.encode(JSON.stringify(payload));
    const ptr = wasm.oxide_alloc(bytes.length);
    new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
    const outLen = wasm[fnName](ptr, bytes.length);
    wasm.oxide_dealloc(ptr, bytes.length);
    const outPtr = wasm.oxide_result_ptr();
    const outBytes = new Uint8Array(wasm.memory.buffer, outPtr, outLen);
    return JSON.parse(dec.decode(outBytes));
  }

  function updateLabels() {
    srcLabelEl.textContent = fromLang === "cpp" ? "Source (C++)" : "Source (Rust)";
    dstLabelEl.textContent = toLang === "cpp" ? `Output (${cppStdEl.value.toUpperCase()})` : "Output (Rust)";
  }

  function runTranspile() {
    if (!wasm) return;
    updateLabels();
    const res = callWasmJson("oxide_transpile_json", {
      code: srcEl.value,
      from: fromLang,
      to: toLang,
      cpp_std: cppStdEl.value,
      naming_style: namingEl.value,
      strict_safe: false,
      preserve_comments: true,
    });
    if (!res) return;
    if (res.ok) {
      dstEl.textContent = res.code;
      statusEl.textContent = uiLang === "tr" ? "WASM ile çevrildi" : "Transpiled in browser (WASM)";
      if (res.quality) {
        qualityEl.textContent = `${res.quality.grade} · ${res.quality.score}/100`;
        const qfs = res.quality.quick_fixes || [];
        qfEl.textContent = qfs.length > 0 ? (uiLang === "tr" ? qfs[0].message_tr : qfs[0].message_en) : "";
      }
    } else {
      dstEl.textContent = `// Error: ${res.error}`;
      statusEl.textContent = res.error;
    }
  }

  async function initWasm() {
    try {
      const resp = await fetch("oxide_bridge.wasm");
      if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
      const bytes = await resp.arrayBuffer();
      const inst = await WebAssembly.instantiate(bytes, {});
      wasm = inst.instance.exports;
      wasmStatusEl.textContent = "WASM Ready";
      wasmStatusEl.classList.add("ready");
      runTranspile();
    } catch (e) {
      wasmStatusEl.textContent = `WASM Offline (${e.message})`;
      statusEl.textContent = "Build WASM via: bash scripts/build_wasm.sh";
    }
  }

  presetEl.addEventListener("change", () => {
    const p = PRESETS[presetEl.value];
    if (!p) return;
    fromLang = p.from;
    toLang = p.to;
    srcEl.value = p.code;
    runTranspile();
  });
  srcEl.addEventListener("input", runTranspile);
  cppStdEl.addEventListener("change", runTranspile);
  namingEl.addEventListener("change", runTranspile);
  document.getElementById("pg-swap").addEventListener("click", () => {
    [fromLang, toLang] = [toLang, fromLang];
    runTranspile();
  });
  document.getElementById("pg-lang").addEventListener("click", () => {
    uiLang = uiLang === "en" ? "tr" : "en";
    runTranspile();
  });
  document.getElementById("pg-theme").addEventListener("click", () => {
    const cur = document.documentElement.getAttribute("data-theme");
    document.documentElement.setAttribute("data-theme", cur === "dark" ? "light" : "dark");
  });
  document.getElementById("pg-ir-btn").addEventListener("click", () => {
    const res = callWasmJson("oxide_dump_ir_json", { code: srcEl.value, from: fromLang });
    if (res && res.ok) dstEl.textContent = res.ir;
  });

  srcEl.value = PRESETS.cpp_math.code;
  initWasm();
})();

const vscode = require("vscode");
const { spawn } = require("child_process");

function inferLangs(doc) {
  const id = doc.languageId;
  const file = doc.fileName.toLowerCase();
  if (id === "rust" || file.endsWith(".rs")) {
    return { from: "rust", to: "cpp", targetLangId: "cpp" };
  }
  return { from: "cpp", to: "rust", targetLangId: "rust" };
}

function runOxideBridge(args, stdinText) {
  const cfg = vscode.workspace.getConfiguration("oxidebridge");
  const bin = cfg.get("binaryPath", "oxide-bridge");
  return new Promise((resolve, reject) => {
    const child = spawn(bin, args, { stdio: ["pipe", "pipe", "pipe"] });
    let stdout = "";
    let stderr = "";
    child.stdout.on("data", (d) => (stdout += d.toString()));
    child.stderr.on("data", (d) => (stderr += d.toString()));
    child.on("error", (err) => reject(err));
    child.on("close", (code) => {
      if (code === 0) resolve(stdout);
      else reject(new Error(stderr || `oxide-bridge exited with code ${code}`));
    });
    child.stdin.write(stdinText);
    child.stdin.end();
  });
}

async function openResultBeside(content, language) {
  const doc = await vscode.workspace.openTextDocument({ content, language });
  await vscode.window.showTextDocument(doc, { viewColumn: vscode.ViewColumn.Beside, preserveFocus: true });
}

async function handleTranspile(useSelection) {
  const editor = vscode.window.activeTextEditor;
  if (!editor) return;
  const { from, to, targetLangId } = inferLangs(editor.document);
  const text =
    useSelection && !editor.selection.isEmpty
      ? editor.document.getText(editor.selection)
      : editor.document.getText();
  const cfg = vscode.workspace.getConfiguration("oxidebridge");
  const args = ["transpile", "-", "--from", from, "--to", to, "--cpp-std", cfg.get("cppStd", "c++20")];
  if (cfg.get("idiomaticNames", false)) args.push("--idiomatic-names");
  try {
    const out = await runOxideBridge(args, text);
    await openResultBeside(out, targetLangId);
  } catch (err) {
    vscode.window.showErrorMessage(`OxideBridge error: ${err.message}`);
  }
}

async function handleFfi() {
  const editor = vscode.window.activeTextEditor;
  if (!editor) return;
  const { from, targetLangId } = inferLangs(editor.document);
  const toFfi = from === "rust" ? "h" : "rust";
  try {
    const out = await runOxideBridge(["ffi", "-", "--to", toFfi], editor.document.getText());
    await openResultBeside(out, targetLangId);
  } catch (err) {
    vscode.window.showErrorMessage(`OxideBridge FFI error: ${err.message}`);
  }
}

function activate(context) {
  context.subscriptions.push(
    vscode.commands.registerCommand("oxidebridge.transpileSelection", () => handleTranspile(true)),
    vscode.commands.registerCommand("oxidebridge.transpileFile", () => handleTranspile(false)),
    vscode.commands.registerCommand("oxidebridge.generateFfi", handleFfi)
  );
}

function deactivate() {}

module.exports = { activate, deactivate };

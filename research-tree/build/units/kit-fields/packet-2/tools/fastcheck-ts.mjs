// fastcheck-ts.mjs: a worker kept up.  usage: node tools/fastcheck-ts.mjs <typescript module dir> <project root>
// stdin JSON lines: {"file": relpath, "base_text": t} (the authors' text of the file, given once) -> {"ok":true,"base_errors":n}
//                   {"file": relpath, "text": t}       -> {"ok": bool, "errors": [...], "ms": n}
// Syntactic and semantic diagnostics of that one file from a LanguageService kept up; an error counts only if the authors' text lacks it.
import fs from 'node:fs'; import path from 'node:path'; import readline from 'node:readline'; import { createRequire } from 'node:module';
const [, , tsDir, rootArg] = process.argv; const ts = createRequire(import.meta.url)(path.resolve(tsDir)); const root = path.resolve(rootArg).split(path.sep).join('/');
const cfgPath = ts.findConfigFile(root, ts.sys.fileExists, 'tsconfig.json'); let options = { allowJs: true, noEmit: true }, names = [];
if (cfgPath && cfgPath.startsWith(root)) { const c = ts.readConfigFile(cfgPath, ts.sys.readFile); const p = ts.parseJsonConfigFileContent(c.config, ts.sys, path.dirname(cfgPath)); options = { ...p.options, noEmit: true }; names = p.fileNames; }
else names = ts.sys.readDirectory(root, ['.ts', '.tsx', '.js'], ['**/node_modules/**'], []);
const over = new Map(); let ver = 1; const verOf = new Map();
const abs = (rel) => root + '/' + rel.replace(/^\/+/, '');
const host = { getScriptFileNames: () => names, getScriptVersion: (f) => String(verOf.get(f) || 0), getCurrentDirectory: () => root, getCompilationSettings: () => options, getDefaultLibFileName: (o) => ts.getDefaultLibFilePath(o),
  getScriptSnapshot: (f) => { if (over.has(f)) return ts.ScriptSnapshot.fromString(over.get(f)); const t = ts.sys.readFile(f); return t === undefined ? undefined : ts.ScriptSnapshot.fromString(t); },
  fileExists: (f) => over.has(f) || ts.sys.fileExists(f), readFile: (f) => (over.has(f) ? over.get(f) : ts.sys.readFile(f)), directoryExists: ts.sys.directoryExists, getDirectories: ts.sys.getDirectories, readDirectory: ts.sys.readDirectory, realpath: ts.sys.realpath };
const ls = ts.createLanguageService(host, ts.createDocumentRegistry());
const keysOf = (f) => { const d = [...ls.getSyntacticDiagnostics(f), ...ls.getSemanticDiagnostics(f)]; return d.map((x) => x.code + ': ' + ts.flattenDiagnosticMessageText(x.messageText, ' ')); };
const withText = (f, text, fn) => { const had = over.has(f); const old = over.get(f); over.set(f, text); verOf.set(f, ++ver); try { return fn(); } finally { if (had) over.set(f, old); else over.delete(f); verOf.set(f, ++ver); } };
if (!names.includes('')) { /* project files fixed at start */ }
const base = new Map();
const rl = readline.createInterface({ input: process.stdin });
rl.on('line', (line) => { if (!line.trim()) return; let out;
  try { const m = JSON.parse(line); const f = abs(m.file); const t0 = process.hrtime.bigint(); if (!names.includes(f)) names.push(f);
    if ('base_text' in m) { const k = new Set(withText(f, m.base_text, () => keysOf(f))); base.set(f, k); out = { ok: true, base_errors: k.size }; }
    else { if (!base.has(f)) base.set(f, new Set(keysOf(f))); const errs = withText(f, m.text, () => keysOf(f)).filter((e) => !base.get(f).has(e)); out = { ok: !errs.length, errors: [...new Set(errs)], ms: Number(process.hrtime.bigint() - t0) / 1e6 }; } }
  catch (e) { out = { ok: false, errors: ['worker error: ' + String(e.message).slice(0, 150)], ms: 0 }; }
  process.stdout.write(JSON.stringify(out) + '\n'); });

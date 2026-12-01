// C-070: the failure-mode checks of migration/FAILURE-MODES.md, each under its own id (FM-nn.name). Levels as each entry says.
// A check that needs the Rust toolchain or the workspace PLAN.md names fails with "not installed" or "not built" until they exist.
// A check whose body is not written yet fails with "check body not written: <what it needs>"; it is never a pass.
import fs from 'node:fs';
import os from 'node:os';
import { dataCheck } from './data.mjs';
import { FM_BODIES } from './fm-more.mjs';
import path from 'node:path';
import { HERE, RW, ROOT, run, cannot, needCargo, needWorkspace, needFile, grepRust, hitText, toolVersion, readJson, rel, targets, walk } from './lib.mjs';

const ALL = [1, 2, 3];
const out = [];
const add = (id, levels, title, fn) => out.push({ id, levels, title, run: fn });
// RCHK2: the bodies are in fm-more.mjs; an id without one there still fails with "check body not written".
const todo = (id, levels, title, needs) => add(id, levels, title, FM_BODIES[id] || (() => cannot('check body not written: needs ' + needs)));

const lastLine = (r) => ((r.err + r.out).trim().split('\n').filter(Boolean).slice(-1)[0] || '').slice(0, 160);
function cargo(args, label, env) {
  needCargo(); needWorkspace();
  const r = run('cargo', args, { cwd: RW, timeout: 1800e3, env });
  return { value: r.code === 0 ? 'exit 0' : 'exit ' + r.code + ': ' + lastLine(r), pass: r.code === 0, r, label };
}
function none(re, dirs, opts) {                                          // pass when no line matches
  needWorkspace(); const h = grepRust(re, dirs, opts); return { value: hitText(h) + ' matches', pass: h.length === 0 };
}
// l2-fix-fm-scans (owner r58-0054, item d): CK/allow-list.txt holds whole lines, as the migration hook reads it (a line
// passes when its trimmed text equals an entry); a line starting "# " (or a bare "#") is the reason of the entry below it.
export function parseAllow(text) { return text.split('\n').map((x) => x.trim()).filter((x) => x && x !== '#' && !x.startsWith('# ')); }
function allowList() { try { return parseAllow(fs.readFileSync(path.join(HERE, 'allow-list.txt'), 'utf8')); } catch { return []; } }
function addedLines(re, ctx, o = {}) {                                   // added lines of RW/**/*.rs since BASE that match
  needWorkspace();
  const base = ctx.opts.base || targets().base; if (!base) cannot('no BASE commit given (--base <commit>, the commit the step started from)');
  return addedIn({ cwd: ROOT, dir: rel(RW), base, re, allow: allowList(), ...o });
}
// step 0.4 (the coordinator): git diff shows no untracked file, and nothing of the workspace is committed during level 1, so
// every line of an untracked file under dir counts as added; the allow list applies the same way.
// l2-fix-fm-scans (owner r58-0054, item d): the rules of FM-02.allow, FM-03.grep and FM-25.grep name added lines in
// RW/**/*.rs, so only files whose path matches `files` are read (fixtures, word lists and scripts under RW are not Rust
// code); an entry of the allow list passes a line whose trimmed text equals it (no longer any line containing it); with
// `code` the line is tested without its comments and string or character literals (rustCode), for a rule about a keyword.
// Returns [{ file, line, text }] (line: the line number in the file as it is now).
export function addedIn({ cwd, dir, base, re, allow = [], files = /\.rs$/, code = false }) {
  const r = run('git', ['diff', '--no-color', '--no-ext-diff', base, '--', dir], { cwd, timeout: 60e3 }); if (r.code !== 0) cannot('git diff failed: ' + lastLine(r));
  const added = new Map(), put = (f, n, t) => { if (!added.has(f)) added.set(f, []); added.get(f).push({ file: f, line: n, text: t.replace(/\r$/, '') }); };
  let file = null, n = 0, oldLeft = 0, newLeft = 0;
  for (const l of r.out.split('\n')) {
    if (oldLeft <= 0 && newLeft <= 0) {                                  // between hunks: file and hunk headers
      if (l.startsWith('+++ ')) { file = l.startsWith('+++ b/') && files.test(l.slice(6)) ? l.slice(6) : null; continue; }
      const h = /^@@ -\d+(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/.exec(l); if (h) { oldLeft = h[1] === undefined ? 1 : +h[1]; n = +h[2]; newLeft = h[3] === undefined ? 1 : +h[3]; }
      continue;
    }
    if (l.startsWith('+')) { if (file) put(file, n, l.slice(1)); n++; newLeft--; } else if (l.startsWith('-')) oldLeft--; else if (l.startsWith(' ') || l === '') { n++; oldLeft--; newLeft--; }
  }
  const u = run('git', ['ls-files', '--others', '--exclude-standard', '-z', '--', dir], { cwd, timeout: 60e3 }); if (u.code !== 0) cannot('git ls-files failed: ' + lastLine(u));
  for (const f of u.out.split('\0').filter((x) => x && files.test(x))) { let b; try { b = fs.readFileSync(path.join(cwd, f)); } catch { continue; } if (b.length > 4e6 || b.includes(0)) continue; b.toString('utf8').split('\n').forEach((l, i) => put(f, i + 1, l)); }
  const hits = [];
  for (const [f, list] of added) {
    let lines = null; if (code) { try { lines = rustCode(fs.readFileSync(path.join(cwd, f), 'utf8')).split('\n'); } catch { lines = null; } }
    for (const h of list) if (re.test(lines ? (lines[h.line - 1] || '') : h.text) && !allow.includes(h.text.trim())) hits.push(h);
  }
  return hits;
}
// The text of a Rust source with every comment (line, block, nested block) and every string, raw string, byte string and
// character literal replaced by spaces; line breaks and offsets are kept, so a position or line number in the result is one
// in the source. Lifetimes ('a) stay code.
export function rustCode(src) {
  const o = src.split(''), len = src.length, word = (k) => k >= 0 && /\w/.test(src[k]);
  const blank = (a, b) => { for (let k = a; k < b && k < len; k++) if (o[k] !== '\n' && o[k] !== '\r') o[k] = ' '; return Math.min(b, len); };
  const CH = /'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]{1,6}\}|[^\n])|[^\\'\n])'/y, RAW = /(?:b|c)?r(#*)"/y, STR = /(?:b|c)?"/y;
  let i = 0;
  while (i < len) {
    const c = src[i], d = src[i + 1];
    if (c === '/' && d === '/') { const j = src.indexOf('\n', i); i = blank(i, j < 0 ? len : j); continue; }
    if (c === '/' && d === '*') { let depth = 1, j = i + 2; while (j < len && depth) { if (src[j] === '/' && src[j + 1] === '*') { depth++; j += 2; } else if (src[j] === '*' && src[j + 1] === '/') { depth--; j += 2; } else j++; } i = blank(i, j); continue; }
    if (!word(i - 1) || c === '"') {
      RAW.lastIndex = i; let m = RAW.exec(src);
      if (m) { const close = '"' + m[1], j = src.indexOf(close, i + m[0].length); i = blank(i, j < 0 ? len : j + close.length); continue; }
      STR.lastIndex = i; m = STR.exec(src);
      if (m) { let j = i + m[0].length; while (j < len && src[j] !== '"') j += src[j] === '\\' ? 2 : 1; i = blank(i, j + 1); continue; }
      if (c === 'b' && d === '\'') { CH.lastIndex = i + 1; m = CH.exec(src); if (m) { i = blank(i, i + 1 + m[0].length); continue; } }
    }
    if (c === '\'') { CH.lastIndex = i; const m = CH.exec(src); if (m) { i = blank(i, i + m[0].length); continue; } }
    i++;
  }
  return o.join('');
}
// FM-09.grep: the process starts of node in Rust sources ([{ path (/), text }]). A start is `Command::new(<program>)`; the
// program is resolved when it is a string literal, a const, static or let bound to one in the same file, or a parameter
// of the enclosing function (then each call of that function, in any file, gives its literal in that place). A program is
// node when the last part of its path is node or nodejs, with or without .exe. Test code (a tests.rs or a tests/ folder,
// an item under #[cfg(test)]) is returned apart. Returns { hits, tests }: [{ file, line }].
const NODE_PROGRAM = /^node(js)?(\.exe)?$/i;
export function nodeStarts(files) {
  const fs2 = files.map((f) => { const code = rustCode(f.text); return { ...f, code, test: /(^|\/)tests(\/|\.rs$)/.test(f.path) ? [[0, f.text.length]] : testSpans(code) }; });
  const lineOf = (f, p) => f.text.slice(0, p).split('\n').length, inTest = (f, p) => f.test.some(([a, b]) => p >= a && p < b);
  const litAt = (f, p) => { const m = /^\s*&?\s*(?:r(#*)"([\s\S]*?)"\1|"((?:[^"\\]|\\.)*)")/.exec(f.text.slice(p, p + 400)); return !m ? null : m[2] !== undefined ? m[2] : m[3].replace(/\\\\/g, '\\'); };
  const isNode = (s) => NODE_PROGRAM.test(s.split(/[\\/]/).pop());
  const hits = [], tests = [], wrappers = [], seen = new Set();
  const found = (f, p) => { const k = f.path + ':' + p; if (seen.has(k)) return; seen.add(k); (inTest(f, p) ? tests : hits).push({ file: f.path, line: lineOf(f, p) }); };
  for (const f of fs2) for (const m of f.code.matchAll(/\bCommand::new\s*\(/g)) {
    const [arg] = argSpans(f.code, m.index + m[0].length); if (!arg) continue;
    let lit = litAt(f, arg[0]);
    if (lit === null) {
      const id = /^\s*&?\s*([A-Za-z_]\w*)\s*$/.exec(f.code.slice(arg[0], arg[1])); if (!id) continue;
      const b = new RegExp('\\b(?:const|static|let)\\s+(?:mut\\s+)?' + id[1] + '\\b\\s*(?::[^=;]*)?=', 'g');
      for (const x of f.code.slice(0, m.index).matchAll(b)) { const v = litAt(f, x.index + x[0].length); if (v !== null) lit = v; }
      if (lit === null) { const w = enclosingParam(f.code, m.index, id[1]); if (w) wrappers.push(w); continue; }
    }
    if (isNode(lit)) found(f, m.index);
  }
  for (const w of wrappers) for (const f of fs2) for (const m of f.code.matchAll(new RegExp('\\b' + w.name + '\\s*\\(', 'g'))) {
    if (/\bfn\s+$/.test(f.code.slice(Math.max(0, m.index - 12), m.index))) continue;     // the definition itself
    const a = argSpans(f.code, m.index + m[0].length)[w.index]; const lit = a ? litAt(f, a[0]) : null; if (lit !== null && isNode(lit)) found(f, m.index);
  }
  return { hits, tests };
}
// The spans [start, end) of the top-level arguments of a call whose "(" ends just before p (code text: literals blanked).
function argSpans(code, p) {
  const out = []; let depth = 0, s = p;
  for (let i = p; i < code.length; i++) {
    const c = code[i];
    if ('([{'.includes(c)) depth++;
    else if (')]}'.includes(c)) { if (depth === 0) { if (i > s) out.push([s, i]); return out; } depth--; }
    else if (c === ',' && depth === 0) { out.push([s, i]); s = i + 1; }
  }
  return out;
}
// The function around position p whose parameter list holds `id`: { name, index } (index: the parameter's place), or null.
function enclosingParam(code, p, id) {
  let best = null; for (const m of code.slice(0, p).matchAll(/\bfn\s+([A-Za-z_]\w*)/g)) best = m;
  if (!best) return null;
  const open = code.indexOf('(', best.index + best[0].length); if (open < 0 || open > p) return null;
  const ps = argSpans(code, open + 1).map(([a, b]) => code.slice(a, b).trim());
  const index = ps.findIndex((x) => new RegExp('^(?:mut\\s+)?' + id + '\\s*:').test(x));
  return index < 0 ? null : { name: best[1], index: ps[0] && /^&?\s*(mut\s+)?self\b/.test(ps[0]) ? index - 1 : index };
}
// The spans of the items under #[cfg(test)] in code text: from the attribute to the end of the item's { } block or its ";".
function testSpans(code) {
  const out = [];
  for (const m of code.matchAll(/#\[cfg\(test\)\]/g)) {
    const i = m.index + m[0].length, b = code.indexOf('{', i), s = code.indexOf(';', i);
    if (b < 0 || (s >= 0 && s < b)) { out.push([m.index, s < 0 ? code.length : s + 1]); continue; }
    let depth = 0, j = b; for (; j < code.length; j++) { if (code[j] === '{') depth++; else if (code[j] === '}' && --depth === 0) break; }
    out.push([m.index, j + 1]);
  }
  return out;
}
// step 0.4: FM-02.count. The test cases of the checks' own test files and the #[test] functions per crate of the workspace,
// now, at the BASE commit (read from git) and as kept in budgets.json testsAtBase (put there at a step's start from
// `node run.mjs --tests-at-base`); the check fails when a count falls below the larger of the two.
const TEST_JS = /(^|[^\w.])test\(\s*['"`]/g, TEST_RS = /^\s*#\[(?:\w+::)*test\]/gm;
export function countTests(files) {                                      // files: [{ path (repository-relative, /), text }]
  const o = {}; for (const { path: p, text } of files) {
    if (/\.test\.mjs$/.test(p) && p.startsWith(rel(HERE) + '/')) o['checks ' + p.split('/').pop()] = (text.match(TEST_JS) || []).length;
    else if (p.endsWith('.rs') && p.startsWith(rel(RW) + '/')) { const k = 'crate ' + ((/\/crates\/([^/]+)\//.exec(p) || [])[1] || '(root)'); o[k] = (o[k] || 0) + (text.match(TEST_RS) || []).length; }
  }
  return o;
}
export function testsNow() {
  const files = []; const go = (dir) => { if (!fs.existsSync(dir)) return; for (const e of fs.readdirSync(dir, { withFileTypes: true })) { const f = path.join(dir, e.name); if (e.isDirectory()) { if (e.name !== 'target' && e.name !== 'node_modules' && e.name !== '.git') go(f); } else if (/\.(rs|test\.mjs)$/.test(e.name)) files.push({ path: rel(f), text: fs.readFileSync(f, 'utf8') }); } };
  for (const n of fs.readdirSync(HERE)) if (n.endsWith('.test.mjs')) files.push({ path: rel(path.join(HERE, n)), text: fs.readFileSync(path.join(HERE, n), 'utf8') });
  go(RW); return countTests(files);
}
export function testsAt(base) {
  const r = run('git', ['ls-tree', '-r', '--name-only', base, '--', rel(HERE), rel(RW)], { timeout: 60e3 }); if (r.code !== 0) cannot('git ls-tree failed: ' + lastLine(r));
  return countTests(r.out.split('\n').filter((p) => /\.(rs|test\.mjs)$/.test(p) && !/\/target\//.test(p)).map((p) => ({ path: p, text: run('git', ['show', base + ':' + p], { timeout: 60e3 }).out })));
}
export function testsFloor(now, ...floors) {
  const fell = []; for (const f of floors) for (const [k, n] of Object.entries(f || {})) if (typeof n === 'number' && (now[k] || 0) < n && !fell.some((x) => x.startsWith(k + ' '))) fell.push(k + ' ' + (now[k] || 0) + ' < ' + n);
  return { pass: !fell.length, fell };
}
const conf = () => readJson(needFile('app/src-tauri/tauri.conf.json'));
const cargoToml = () => fs.readFileSync(needFile('Cargo.toml'), 'utf8');
const tomlSection = (text, name) => { const i = text.indexOf('[' + name + ']'); if (i < 0) return ''; const rest = text.slice(i + name.length + 2), j = rest.search(/^\[/m); return j < 0 ? rest : rest.slice(0, j); };

// ---- base checks B1 to B4 and the lint table L (every step of every level)
add('FM-base.fmt', ALL, 'B1 cargo fmt --all --check', () => cargo(['fmt', '--all', '--check']));
add('FM-base.clippy', ALL, 'B2 cargo clippy with -D warnings', () => cargo(['clippy', '--workspace', '--all-targets', '--locked', '--', '-D', 'warnings']));
add('FM-base.test', ALL, 'B3 cargo test --workspace --locked', () => cargo(['test', '--workspace', '--locked']));
add('FM-base.release', ALL, 'B4 cargo test --workspace --release --locked', () => cargo(['test', '--workspace', '--release', '--locked']));
const LINTS = ['unwrap_used', 'expect_used', 'panic', 'todo', 'unimplemented', 'dbg_macro', 'indexing_slicing', 'string_slice', 'arithmetic_side_effects', 'cast_possible_truncation', 'cast_sign_loss', 'cast_precision_loss', 'float_cmp', 'debug_assert_with_mut_call', 'or_fun_call', 'unwrap_in_result', 'let_underscore_must_use', 'let_underscore_future', 'await_holding_lock', 'await_holding_refcell_ref', 'large_futures', 'unused_async', 'redundant_clone', 'clone_on_ref_ptr', 'needless_pass_by_value', 'mutex_atomic', 'large_enum_variant', 'large_stack_arrays', 'undocumented_unsafe_blocks', 'print_stdout', 'print_stderr', 'exit', 'wildcard_dependencies'];
add('FM-base.lints', ALL, 'the lint table L is set to deny in Cargo.toml', () => {
  const t = cargoToml(), c = tomlSection(t, 'workspace.lints.clippy'), r = tomlSection(t, 'workspace.lints.rust');
  const miss = LINTS.filter((l) => !new RegExp('^' + l + '\\s*=\\s*"(deny|forbid)"', 'm').test(c) && !new RegExp('^' + l + '\\s*=\\s*\\{[^}]*level\\s*=\\s*"(deny|forbid)"', 'm').test(c));
  if (!/^unsafe_code\s*=\s*"forbid"/m.test(r)) miss.push('unsafe_code');
  return { value: miss.length + ' lints missing' + (miss.length ? ' (' + miss.slice(0, 4).join(', ') + ')' : ''), pass: miss.length === 0 };
});

// ---- FM-01 to FM-36
add('FM-01.data', [1], 'data parity: 0 facts of the old output missing or different (the C-030 comparison)', dataCheck);
todo('FM-01.picture', [2], 'picture parity on the 88 layouts', 'the Wasm picture module');
todo('FM-01.hooks', [3], 'hook decisions equal on recorded payloads', 'the Rust hooks program and C:/rust-work/fixtures/<stamp>/hooks/');
todo('FM-01.breakit', ALL, 'each parity check fails when one fact is removed', 'the Rust reader (the compare function itself is proved in run.test.mjs)');
add('FM-01.oracle', ALL, 'oracle files unchanged', () => {
  const f = needFile('oracle.sha256', HERE), dir = 'C:/rust-work/oracle';
  if (!fs.existsSync(dir)) cannot('not built: ' + dir + ' does not exist');
  const want = Object.fromEntries(fs.readFileSync(f, 'utf8').split('\n').filter(Boolean).map((l) => { const [h, n] = l.split(/\s+\*?/); return [n, h]; }));
  const bad = []; for (const n of Object.keys(want)) { const p = path.join(dir, n); if (!fs.existsSync(p) || run('node', ['-e', 'process.stdout.write(require("crypto").createHash("sha256").update(require("fs").readFileSync(process.argv[1])).digest("hex"))', p]).out !== want[n]) bad.push(n); }
  return { value: bad.length + ' oracle files changed or missing', pass: bad.length === 0 };
});
add('FM-02.hash', ALL, 'protected files equal CK/protected.sha256', () => {
  const f = needFile('protected.sha256', HERE); needWorkspace();
  const bad = []; for (const l of fs.readFileSync(f, 'utf8').split('\n').filter(Boolean)) {
    const [h, n] = l.split(/\s+\*?/), p = path.resolve(ROOT, n); let text; try { text = fs.readFileSync(p); } catch { bad.push(n); continue; }
    if (require_sha(text) !== h) bad.push(n);
  }
  return { value: bad.length + ' protected files changed (' + bad.slice(0, 3).join(', ') + ')', pass: bad.length === 0 };
});
add('FM-02.allow', ALL, 'no allow, expect, ignore or skip added', (ctx) => { const h = addedLines(/#!?\[(allow|expect)\(|#\[ignore|\.skip\(/, ctx); return { value: hitText(h) + ' added lines', pass: h.length === 0 }; });
add('FM-02.count', ALL, 'the test count per crate is not below BASE', (ctx) => {
  const kept = (readJson(path.join(HERE, 'budgets.json'), {}) || {}).testsAtBase; if (!kept) cannot('no count at BASE: budgets.json testsAtBase is missing');
  const base = ctx.opts.base || targets().base, atBase = base ? testsAt(base) : {}, now = testsNow(), f = testsFloor(now, kept.counts || kept, atBase);
  const total = Object.values(now).reduce((a, b) => a + b, 0);
  return { value: total + ' tests now (' + Object.entries(now).map(([k, n]) => k + ' ' + n).join(', ') + ')' + (f.fell.length ? '; fell: ' + f.fell.join(', ') : '; none below BASE') + (fs.existsSync(path.join(RW, 'Cargo.toml')) ? '' : '; no Rust workspace yet'), pass: f.pass };
});
export const STUB_RE = /todo!|unimplemented!|not implemented|similarly|same as above|TODO|FIXME|HACK|workaround/;
add('FM-03.grep', ALL, 'no stub words added', (ctx) => { const h = addedLines(STUB_RE, ctx); return { value: hitText(h) + ' added lines', pass: h.length === 0 }; });
add('FM-04.grep', ALL, 'no rounding, narrowing cast or f32 in the logic crates', () => none(/\.round\(\)|\bas (i|u)(8|16|32|64|size)\b|\bf32\b/, ['crates/reader/src', 'crates/picture/src', 'crates/hooks/src'], { skip: /\/js\.rs$/ }));
todo('FM-04.cases', ALL, 'the fixture holds a negative half, NaN, -0, an empty and a non-ASCII string', 'checks/cases.mjs and the fixture');
todo('FM-05.refuse', ALL, 'the migration hook refuses git stash, reset --hard, clean, cargo clean', 'the migration hook (built by another helper in .claude/hooks/) and its log');
todo('FM-06.loop', ALL, 'the hook stops a repair loop of cargo errors', 'the migration hook and its log');
add('FM-06.mask', ALL, 'no Box::leak, Rc<RefCell, more than one Arc<Mutex per crate', () => {
  needWorkspace(); const bad = [];
  for (const c of ['reader', 'server', 'hooks']) {
    const d = ['crates/' + c + '/src'];
    if (grepRust(/Box::leak/, d).length) bad.push(c + ' Box::leak'); if (grepRust(/Rc<RefCell/, d).length) bad.push(c + ' Rc<RefCell');
    if (grepRust(/Arc<Mutex/, d).length > 1) bad.push(c + ' Arc<Mutex');
  }
  return { value: bad.length + ' problems' + (bad.length ? ' (' + bad.join(', ') + ')' : ''), pass: bad.length === 0 };
});
add('FM-07.preflight', ALL, 'the build machine is sound: host, pinned release, a hello-world builds', () => {
  if (!toolVersion('rustc', ['-vV'])) cannot('not installed: rustc');
  const v = run('rustc', ['-vV']).out, host = /host: (\S+)/.exec(v), rls = /release: (\S+)/.exec(v);
  const pin = fs.existsSync(path.join(RW, 'rust-toolchain.toml')) ? /channel\s*=\s*"([^"]+)"/.exec(fs.readFileSync(path.join(RW, 'rust-toolchain.toml'), 'utf8')) : null;
  if (!host || host[1] !== 'x86_64-pc-windows-msvc') return { value: 'host ' + (host && host[1]), pass: false };
  if (pin && rls && pin[1] !== rls[1]) return { value: 'release ' + rls[1] + ' is not the pinned ' + pin[1], pass: false };
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-hello-')), src = path.join(tmp, 'main.rs'), exe = path.join(tmp, 'main.exe');
  fs.writeFileSync(src, 'fn main() { println!("ok"); }\n');
  const b = run('rustc', [src, '-o', exe], { timeout: 120e3 }), x = b.code === 0 ? run(exe, [], { timeout: 20e3 }) : b;
  return { value: 'host ' + host[1] + ', release ' + (rls && rls[1]) + ', hello-world ' + (x.out.trim() === 'ok' ? 'builds and runs' : 'failed: ' + lastLine(b)), pass: x.out.trim() === 'ok' };
});
todo('FM-07.class', ALL, 'cargo output of an environment fault is marked and blocks .rs edits', 'the migration hook and its log');
todo('FM-08.reader', [1], 'the Rust reader median is at or below the JavaScript median (5 runs)', 'CK/bench.mjs and the Rust reader');
todo('FM-08.hooks', [3], 'per tool-call kind the Rust p95 is at or below the Node p95', 'CK/bench.mjs and the Rust hooks program');
add('FM-08.floor', ALL, 'the empty-Node and empty-Rust start times are recorded in CK/budgets.json', () => {
  const b = readJson(path.join(HERE, 'budgets.json'), null); if (!b) cannot('not built: ' + rel(path.join(HERE, 'budgets.json')) + ' is missing (written by step 0.1 once Rust is installed)');
  return { value: 'node ' + b.emptyNodeMs + ' ms, rust ' + b.emptyRustMs + ' ms', pass: Number.isFinite(b.emptyNodeMs) && Number.isFinite(b.emptyRustMs) };
});
// l2-fix-fm-scans (owner r58-0054, item d): the rule is that the Rust program does not call the JavaScript, so the check
// counts process starts of node in RW/**/*.rs (nodeStarts), not .mjs file names in comments, strings and word lists.
// Test code (FM-09.nonode: "the test driver may use node") is listed, not counted.
add('FM-09.grep', ALL, 'no process start of node (node, node.exe) in the Rust code outside its tests', () => {
  needWorkspace(); const files = walk(RW, (x) => x.endsWith('.rs')).map((f) => ({ path: path.relative(RW, f).split(path.sep).join('/'), text: fs.readFileSync(f, 'utf8') }));
  const { hits, tests } = nodeStarts(files);
  return { value: hitText(hits) + ' node process starts' + (tests.length ? '; in test code, not counted: ' + hitText(tests) : ''), pass: hits.length === 0 };
});
todo('FM-09.nonode', ALL, "the level's checks pass with node off the PATH", 'the built program and a PATH without node (the test driver may use it)');
todo('FM-09.install', ALL, 'the installed folder holds no .mjs and no .js beyond the page', 'the installer output (targets.json build.installedDir)');
todo('FM-10.tail', [1], 'cargo test -p server tail_', 'crates/server');
add('FM-10.rescan', [1], 'RESCAN_MS exists and is at most 500', () => {
  needWorkspace(); const h = grepRust(/const\s+RESCAN_MS\b[^=]*=\s*(\d+)/, ['crates/server/src']); if (!h.length) return { value: 'no RESCAN_MS constant', pass: false };
  const n = Number(/=\s*(\d+)/.exec(h[0].text)[1]); return { value: 'RESCAN_MS = ' + n, pass: n <= 500 };
});
todo('FM-11.hostile', ALL, 'a hostile fixture through both readers', 'C:/rust-work/fixtures/hostile/ and the Rust reader');
add('FM-11.feature', ALL, 'serde_json float_roundtrip is on for the reader', () => { const r = cargo(['tree', '-p', 'reader', '-e', 'features']); const n = (r.r.out.match(/serde_json feature "float_roundtrip"/g) || []).length; return { value: n + ' uses', pass: n >= 1 }; });
todo('FM-12.nopanic', ALL, 'no "panicked at" on the hostile fixture and malformed payloads', 'the Rust reader, the hostile fixture and the hooks program');
add('FM-13.profile', ALL, 'the release profile checks overflow, uses lto, one codegen unit, strips', () => {
  const s = tomlSection(cargoToml(), 'profile.release'), need = { 'overflow-checks': 'true', lto: 'true', 'codegen-units': '1', strip: 'true' };
  const bad = Object.entries(need).filter(([k, v]) => !new RegExp('^' + k + '\\s*=\\s*"?' + v + '"?\\s*$', 'm').test(s)).map(([k]) => k);
  return { value: bad.length + ' settings wrong' + (bad.length ? ' (' + bad.join(', ') + ')' : ''), pass: bad.length === 0 };
});
add('FM-14.cmd', [1], 'no #[tauri::command] in a file that uses std::fs', () => {
  needWorkspace(); const d = path.join(RW, 'app', 'src-tauri', 'src'); if (!fs.existsSync(d)) cannot('not built: app/src-tauri/src');
  const bad = []; for (const f of fs.readdirSync(d).filter((x) => x.endsWith('.rs'))) { const t = fs.readFileSync(path.join(d, f), 'utf8'); if (/#\[tauri::command\]\s*(pub\s+)?fn/.test(t) && /std::fs/.test(t)) bad.push(f); }
  return { value: bad.length + ' files' + (bad.length ? ' (' + bad.join(', ') + ')' : ''), pass: bad.length === 0 };
});
todo('FM-14.load', [1], '12 hook lines appended while a read step runs reach the page in time', 'CK/bench-feed.mjs and the Rust server');
todo('FM-15.calls', [2], 'at most 3 Wasm boundary calls in one frame', 'the glue and window.__wasmCalls');
add('FM-15.canvas', [2], 'the picture crate does not use CanvasRenderingContext2d', () => { const r = cargo(['tree', '-p', 'picture', '-e', 'features']); const n = (r.r.out.match(/CanvasRenderingContext2d/g) || []).length; return { value: n + ' uses', pass: n === 0 }; });
// FM-16.allow never downloads (step 0.4 fix): it compares each workspace crate's own direct dependencies (every platform,
// dev and build ones too, as its Cargo.toml declares them) with crates-allow.txt, which `--no-deps` gives without resolving
// the graph; `--offline` makes cargo fail rather than fetch. The build is offline too.
export const FM16_METADATA_ARGS = ['metadata', '--format-version', '1', '--no-deps', '--offline', '--locked'];
export function unlistedDeps(meta, allowText) {                          // names of non-path direct dependencies not allowed
  const ws = new Set(meta.workspace_members), allow = new Set(allowText.split('\n').map((x) => x.trim().split(/\s+/)[0]).filter((w) => w && !w.startsWith('#')));
  const unl = new Set(); for (const p of meta.packages) if (ws.has(p.id)) for (const d of p.dependencies) if (!d.path && !allow.has(d.name)) unl.add(d.name);
  return [...unl];
}
add('FM-16.allow', ALL, 'every direct dependency is in CK/crates-allow.txt, and the build passes', () => {
  needCargo(); needWorkspace(); const f = needFile('crates-allow.txt', HERE);
  const r = run('cargo', FM16_METADATA_ARGS, { cwd: RW, timeout: 300e3 }); if (r.code !== 0) return { value: 'cargo metadata: ' + lastLine(r), pass: false };
  const unl = new Set(unlistedDeps(JSON.parse(r.out), fs.readFileSync(f, 'utf8')));
  const b = cargo(['build', '--workspace', '--locked', '--offline']);
  return { value: unl.size + ' unlisted' + (unl.size ? ' (' + [...unl].slice(0, 4).join(', ') + ')' : '') + '; build ' + b.value, pass: unl.size === 0 && b.pass };
});
add('FM-17.lock', ALL, 'Cargo.lock is committed', () => { needWorkspace(); const r = run('git', ['ls-files', rel(path.join(RW, 'Cargo.lock'))], { timeout: 30e3 }); return { value: r.out.trim() ? 'tracked' : 'not tracked by git', pass: !!r.out.trim() }; });
add('FM-17.wbg', [2], 'the wasm-bindgen version in Cargo.lock equals the installed tool', () => {
  const lock = fs.readFileSync(needFile('Cargo.lock'), 'utf8'), m = /name = "wasm-bindgen"\nversion = "([^"]+)"/.exec(lock), v = toolVersion('wasm-bindgen');
  if (!v) cannot('not installed: wasm-bindgen'); return { value: 'lock ' + (m && m[1]) + ', tool ' + v, pass: !!m && v.includes(m[1]) };
});
add('FM-18.v1', [1, 2], 'no Tauri 1 settings or calls; the tauri crate is 2.x', () => {
  const c = conf(), bad = []; if ('tauri' in c) bad.push('"tauri" key'); const s = JSON.stringify(c); if (/"allowlist"/.test(s)) bad.push('allowlist'); if (/"updater"[^}]*"active"/.test(s)) bad.push('updater active');
  const lock = fs.readFileSync(needFile('Cargo.lock'), 'utf8'), m = /name = "tauri"\nversion = "(\d+)\./.exec(lock); if (!m || m[1] !== '2') bad.push('tauri crate is not 2.x');
  return { value: bad.length + ' problems' + (bad.length ? ' (' + bad.join(', ') + ')' : ''), pass: bad.length === 0 };
});
add('FM-19.caps', [1], 'capability files name one window and no fs: or shell: permission', () => {
  needWorkspace(); const d = path.join(RW, 'app', 'src-tauri', 'capabilities'); if (!fs.existsSync(d)) cannot('not built: app/src-tauri/capabilities');
  const bad = []; for (const f of fs.readdirSync(d)) { const t = fs.readFileSync(path.join(d, f), 'utf8'); if (/"windows"\s*:\s*\[\s*"\*"/.test(t) || /"(fs|shell):/.test(t)) bad.push(f); }
  return { value: bad.length + ' files' + (bad.length ? ' (' + bad.join(', ') + ')' : ''), pass: bad.length === 0 };
});
add('FM-19.asset', [1], 'the asset protocol is off', () => { const a = ((conf().app || {}).security || {}).assetProtocol; return { value: a && a.enable ? 'enabled' : 'off', pass: !(a && a.enable) }; });
todo('FM-19.guard', [1], 'GET /file refuses .., C:/Windows, .git/config, a file over 300 KB, another site', 'the Rust server running (same requests as C-046)');
todo('FM-19.bind', [1], 'only 127.0.0.1 listens on 7419', 'the Rust program running and netstat');
add('FM-20.csp', [2], "the content policy allows 'wasm-unsafe-eval' and not 'unsafe-eval'", () => {
  const csp = ((conf().app || {}).security || {}).csp; if (csp === undefined || csp === null) return { value: 'no csp set', pass: true };
  const s = typeof csp === 'string' ? csp : JSON.stringify(csp); return { value: /'wasm-unsafe-eval'/.test(s) && !/'unsafe-eval'/.test(s) ? 'ok' : 'csp lacks wasm-unsafe-eval or has unsafe-eval', pass: /'wasm-unsafe-eval'/.test(s) && !/'unsafe-eval'/.test(s) };
});
todo('FM-20.ready', [2], 'window.__wasmReady is true within 2 s', 'the real window');
todo('FM-21.where', ALL, 'a bad line is reported with its file and line, and a skipped count', 'the Rust reader and the hostile fixture');
todo('FM-22.table', [1, 3], 'cargo test -p reader paths_', 'crates/reader tests');
add('FM-22.grep', [1, 3], 'no canonicalize outside guard.rs, no format!("{}/{}") path joins', () => none(/canonicalize\(|format!\("\{\}[/\\]\{\}"/, ['.'], { skip: /\/guard\.rs$/ }));
todo('FM-23.held', [1, 3], 'reads succeed while another process holds the file open', 'a test in crates/reader or server');
add('FM-23.grep', [1, 3], 'no share_mode( in the Rust code', () => none(/share_mode\(/, ['.']));
add('FM-24.features', ALL, 'cargo check with all features and with none', () => { const a = cargo(['check', '--workspace', '--all-targets', '--all-features', '--locked']); if (!a.pass) return a; return cargo(['check', '--workspace', '--all-targets', '--no-default-features', '--locked']); });
add('FM-24.wasm', [2], 'clippy on the picture crate for wasm32', () => cargo(['clippy', '-p', 'picture', '--target', 'wasm32-unknown-unknown', '--locked', '--', '-D', 'warnings']));
// l2-fix-fm-scans (owner r58-0054, item d): the rule is about the keyword, so each added line is read without its comments
// and literals: the content policy string 'wasm-unsafe-eval' (which FM-20 requires) and a comment naming it are not `unsafe`.
add('FM-25.grep', ALL, 'no unsafe added', (ctx) => { const h = addedLines(/\bunsafe\b/, ctx, { code: true }); return { value: hitText(h) + ' added lines', pass: h.length === 0 }; });
add('FM-26.tree', [3], 'the hooks program has no more dependencies than CK/budgets.json allows', () => {
  const b = readJson(path.join(HERE, 'budgets.json'), null); if (!b || !Number.isFinite(b.hooksTree)) cannot('not built: budgets.json has no hooksTree number (set at the first pass)');
  const r = cargo(['tree', '-p', 'harness-hooks', '-e', 'normal', '--prefix', 'none']); const n = new Set(r.r.out.split('\n').filter(Boolean)).size; return { value: n + ' (budget ' + b.hooksTree + ')', pass: n <= b.hooksTree };
});
add('FM-26.async', [3], 'the hooks program does not use tokio', () => { const r = cargo(['tree', '-p', 'harness-hooks', '-i', 'tokio']); const found = /^tokio v/m.test(r.r.out); return { value: found ? 'tokio is in the tree' : 'not in the tree', pass: !found }; });
todo('FM-26.size', ALL, 'exe, wasm and gzip sizes written to checks/work/sizes.json (budgets.json is protected); the page with its Wasm at most 500,000 bytes', 'the built program');
todo('FM-27.count', ALL, 'cargo build runs per helper and the first clean-build time', 'the migration hook log');
todo('FM-28.pipe', [3], 'each hook run with stdout closed early exits as defined, no panic', 'the Rust hooks program');
add('FM-29.grep', [2], 'memory.buffer only inside function views(', () => {
  needWorkspace(); const d = path.join(RW, 'glue'); if (!fs.existsSync(d)) cannot('not built: rust/glue');
  const bad = []; for (const f of fs.readdirSync(d).filter((x) => /\.(js|mjs)$/.test(x))) { let depth = 0, inViews = false, start = 0; fs.readFileSync(path.join(d, f), 'utf8').split('\n').forEach((l, i) => {
    if (/function views\(/.test(l)) { inViews = true; start = depth; } if (/memory\.buffer/.test(l) && !inViews) bad.push(f + ':' + (i + 1));
    depth += (l.match(/\{/g) || []).length - (l.match(/\}/g) || []).length; if (inViews && depth <= start && !/function views\(/.test(l)) inViews = false; }); }
  return { value: bad.length + ' uses outside views()', pass: bad.length === 0 };
});
todo('FM-29.grow', [2], 'a 64 MB memory growth between frames changes nothing', 'a test build of the glue');
add('FM-30.hook', [2], 'the Wasm start function sets a panic hook', () => { needWorkspace(); const h = grepRust(/panic::set_hook/, ['crates/picture/src', 'glue']); return { value: h.length + ' set_hook calls', pass: h.length >= 1 }; });
todo('FM-30.errors', [2], 'malformed input to every export returns an error value; no "unreachable" in the console', 'the Wasm picture module');
add('FM-31.emit', [1], 'no emit( inside a for, while or loop body', () => {
  needWorkspace(); const d = path.join(RW, 'app', 'src-tauri', 'src'); if (!fs.existsSync(d)) cannot('not built: app/src-tauri/src');
  const bad = []; for (const f of fs.readdirSync(d).filter((x) => x.endsWith('.rs'))) { const stack = []; let depth = 0; fs.readFileSync(path.join(d, f), 'utf8').split('\n').forEach((l, i) => {
    const loop = /\b(for|while|loop)\b[^{]*\{/.test(l); if (/\bemit\(/.test(l) && (stack.length || loop)) bad.push(f + ':' + (i + 1));
    const o = (l.match(/\{/g) || []).length, c = (l.match(/\}/g) || []).length; if (loop) stack.push(depth + o - c); depth += o - c; while (stack.length && depth < stack[stack.length - 1]) stack.pop(); }); }
  return { value: bad.length + ' emits in loops', pass: bad.length === 0 };
});
add('FM-32.conf', [1], 'the installer is nsis with the embedded WebView2 bootstrapper', () => {
  const b = conf().bundle || {}, ok = JSON.stringify(b.targets) === '["nsis"]' && (((b.windows || {}).webviewInstallMode || {}).type) === 'embedBootstrapper';
  return { value: ok ? 'ok' : 'bundle.targets or webviewInstallMode is not as wanted', pass: ok };
});
add('FM-33.conf', [1], 'identifier and useHttpsScheme equal CK/release-config.json', () => {
  const rc = readJson(path.join(HERE, 'release-config.json'), null); if (!rc) cannot('not built: ' + rel(path.join(HERE, 'release-config.json')) + ' (written after the first release)');
  const c = conf(), w = ((c.app || {}).windows || [])[0] || {}, ok = c.identifier === rc.identifier && w.useHttpsScheme === rc.useHttpsScheme; return { value: ok ? 'ok' : 'differs from the first release', pass: ok };
});
todo('FM-33.port', [1], 'started with 7419 taken, the page still shows with settings kept', 'the Rust program running');
add('FM-34.dnd', [1], 'drag handling stays the page\'s (dragDropEnabled false)', () => {
  needWorkspace();
  const html = fs.readFileSync(path.join(ROOT, 'docs/program/monitor/round9/tool/index.html'), 'utf8'), uses = /dragstart|ondrop|draggable|dataTransfer/.test(html);
  if (!uses) return { value: 'the page uses no HTML drag handling', pass: true };
  const w = ((conf().app || {}).windows || [])[0] || {}; return { value: 'dragDropEnabled ' + w.dragDropEnabled, pass: w.dragDropEnabled === false };
});
add('FM-35.sig', [1], 'a given-out installer is signed (Valid)', (ctx) => {
  const inst = (targets().build || {}).installer;
  if (!ctx.opts['given-out']) return { value: 'not a given-out build (run with --given-out for one that is)', pass: true };
  if (!inst || !fs.existsSync(inst)) cannot('not built: no installer at targets.json build.installer');
  const r = run('powershell', ['-NoProfile', '-Command', "(Get-AuthenticodeSignature '" + inst + "').Status"], { timeout: 60e3 }); return { value: r.out.trim(), pass: r.out.trim() === 'Valid' };
});
add('FM-36.none', ALL, 'no updater plugin or key', () => {
  const c = conf(), lock = fs.readFileSync(needFile('Cargo.lock'), 'utf8'), bad = [];
  if (((c.plugins || {}).updater) !== undefined) bad.push('plugins.updater'); if (/tauri-plugin-updater/.test(lock)) bad.push('tauri-plugin-updater');
  return { value: bad.length + ' found', pass: bad.length === 0 };
});

import crypto from 'node:crypto';
function require_sha(buf) { return crypto.createHash('sha256').update(buf).digest('hex'); }
export const FM_CHECKS = out;

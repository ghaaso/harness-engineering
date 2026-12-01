// The checks of CHECKS.md 3.C to 3.F that are not page checks, written by RCHK2: what failed in words (C-032), reading time
// (C-040), safe reading and local only (C-046), the code not exposed (C-047), the clean-machine runs (C-048, C-049), the
// hooks on recorded inputs (C-051, C-052). Helpers for fm-more.mjs: the hook corpus, the timed runs, the listeners.
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { HERE, ROOT, TOOL, MON, RW, run, cannot, targets, sha, rel, sleep } from './lib.mjs';
import { target, stopTarget, until, fill } from './drive.mjs';
import { fixtureOf, readerCmd } from './data.mjs';
import { base } from './page.mjs';
import { sides, runsOf, timesFloor } from './floors.mjs';
import { makeSample } from './make-fixture.mjs';
import { pathToFileURL } from 'node:url';

export const median = (a) => { const b = [...a].sort((x, y) => x - y); return b.length % 2 ? b[(b.length - 1) / 2] : (b[b.length / 2 - 1] + b[b.length / 2]) / 2; };
export const p95 = (a) => { const b = [...a].sort((x, y) => x - y); return b[Math.max(0, Math.ceil(b.length * 0.95) - 1)]; };
const res = (ctx, value, pass, measure) => (ctx.baselineMode ? { value: 'measured: ' + value, pass: true, measure } : { value, pass });
// a whole process, timed from outside (FM-08)
export function timeRun(cmd, args, o = {}) { const t0 = process.hrtime.bigint(); const r = spawnSync(cmd, args, { cwd: o.cwd || ROOT, env: { ...process.env, ...(o.env || {}) }, input: o.input, shell: !!o.shell, encoding: 'utf8', windowsHide: true, timeout: o.timeout || 600e3, maxBuffer: 512 * 1024 * 1024 }); return { ms: Number(process.hrtime.bigint() - t0) / 1e6, code: r.status, out: r.stdout || '', err: (r.stderr || '') + (r.error ? String(r.error.message) : '') }; }

// ---- C-040 and FM-08.reader: five reads of each reader on the main fixture, one after the other
export function readerTimes(ctx, runs = 5, which = ['today', 'build']) {
  const fx = fixtureOf(ctx), out = { today: [], build: [] }, tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-bench-'));
  const preload = pathToFileURL(path.join(HERE, 'fixed-now.mjs')).href, cmd = which.includes('build') ? readerCmd(ctx) : null;
  for (let i = 0; i < runs; i++) {
    if (which.includes('today')) { const r = timeRun(process.execPath, [path.join(HERE, 'today-reader.mjs'), '--home', fx.home, '--repo', fx.repo, '--logs', fx.logs, '--now', String(fx.now), '--out', path.join(tmp, 'today.json')], { env: { NODE_OPTIONS: '--import=' + preload, FIXED_NOW: String(fx.now) } }); if (r.code !== 0) cannot("today's reader failed: " + r.err.trim().split('\n').slice(-1)[0]); out.today.push(Math.round(r.ms)); }
    if (cmd) { const r = timeRun(fill(cmd, fx), [], { shell: true, env: { USERPROFILE: fx.home } }); if (r.code !== 0) cannot('the Rust reader failed: exit ' + r.code); out.build.push(Math.round(r.ms)); }
  }
  fs.rmSync(tmp, { recursive: true, force: true }); return out;
}
// step 0.4 (r57-0083): five reads of each reader, interleaved, in the same run; the build's median no slower than the slowest
// of today's five. With --target today, today's five against themselves.
async function c040(ctx) {
  const { same } = sides(ctx), t = readerTimes(ctx, runsOf(ctx), same ? ['today'] : ['today', 'build']), f = timesFloor(same ? t.today : t.build, t.today);
  if (ctx.baselineMode) return res(ctx, f.text + ' ms', f.pass, t.today);
  return { value: f.text + ' ms' + (same ? " (today's reader against itself)" : ''), pass: f.pass };
}

// ---- C-032 What failed, in words: /fail of today's server and of the build, on the fixture
async function failItems(ctx, which, fxDir) {
  const s = await target({ ...ctx, target: which }, fxDir);
  const ok = await until(async () => { try { return (await fetch(s.origin + '/data.json')).ok; } catch { return false; } }, 120e3, 500); if (ok === null) cannot(which + ': /data.json gave no data in 120 s');
  const data = await (await fetch(s.origin + '/data.json')).json(), keys = new Map();
  for (const e of data.events || []) if (/^hook:[a-z-]+$/.test(e.part) && (e.result === 'failed' || e.result === 'refused') && /^[0-9a-f]{8}$/.test(e.session)) keys.set(e.session + '|' + e.part + '|' + e.result, e);
  const out = {}; for (const k of keys.keys()) { const [session, part, result] = k.split('|'); const r = await fetch(s.origin + '/fail?session=' + session + '&part=' + part + '&result=' + result); out[k] = r.ok ? ((await r.json()).items || []) : null; }
  await stopTarget(); return out;
}
async function c032(ctx) {
  const fx = fixtureOf(ctx), a = await failItems(ctx, 'today', fx.dir);
  if (ctx.target === 'today') return { value: Object.keys(a).length + " (session, hook, result) on the fixture; today against itself", pass: Object.values(a).every((x) => x !== null) };
  const b = await failItems(ctx, 'build', fx.dir), miss = [];
  for (const [k, items] of Object.entries(a)) { const have = new Set((b[k] || []).map((i) => JSON.stringify([i.ms, i.src, i.text]))); for (const i of items || []) if (!have.has(JSON.stringify([i.ms, i.src, i.text]))) miss.push(k + ' ' + String(i.text).slice(0, 40)); }
  return { value: miss.length + ' items of today missing from the build (' + Object.keys(a).length + ' keys)' + (miss.length ? ': ' + miss.slice(0, 2).join('; ') : ''), pass: !miss.length };
}

// ---- process trees, listeners, connections
export function procTree(pids) {
  const r = spawnSync('powershell', ['-NoProfile', '-Command', 'Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId | ConvertTo-Json -Compress'], { encoding: 'utf8', timeout: 60e3, windowsHide: true, maxBuffer: 64 * 1024 * 1024 });
  let list = []; try { list = JSON.parse(r.stdout); } catch { return pids; }
  const keep = new Set(pids); let grew = true; while (grew) { grew = false; for (const p of list) if (keep.has(p.ParentProcessId) && !keep.has(p.ProcessId)) { keep.add(p.ProcessId); grew = true; } } return [...keep];
}
export function sockets(pids) {
  const r = spawnSync('powershell', ['-NoProfile', '-Command', '$p=@(' + pids.join(',') + ');Get-NetTCPConnection | Where-Object { $p -contains $_.OwningProcess } | Select-Object LocalAddress,LocalPort,RemoteAddress,State | ConvertTo-Json -Compress'], { encoding: 'utf8', timeout: 60e3, windowsHide: true });
  try { const j = JSON.parse(r.stdout || '[]'); return (Array.isArray(j) ? j : [j]).map((x) => ({ local: x.LocalAddress, port: x.LocalPort, remote: x.RemoteAddress, state: String(x.State) })); } catch { return []; }
}
const loop = (a) => a === '127.0.0.1' || a === '::1';
const listenState = (s) => s === 'Listen' || s === '2';
export function httpGet(origin, p, headers = {}) {
  const u = new URL(origin); return new Promise((res) => { const q = http.request({ host: '127.0.0.1', port: u.port, path: p, method: 'GET', headers, timeout: 15e3 }, (r) => { let b = ''; r.on('data', (x) => { b += x; }); r.on('end', () => res({ status: r.statusCode, body: b })); }); q.on('error', (e) => res({ status: 0, body: String(e.message) })); q.on('timeout', () => q.destroy()); q.end(); });
}
const refusedText = (r) => { if (r.status >= 400 || r.status === 0) return true; try { const j = JSON.parse(r.body); return j.ok !== true || typeof j.text !== 'string'; } catch { return true; } };
export async function fileRefusals(origin) {
  const work = path.join(HERE, 'work', 'c046'); fs.rmSync(work, { recursive: true, force: true }); fs.mkdirSync(path.join(work, 'envdir'), { recursive: true });
  fs.writeFileSync(path.join(work, 'envdir', '.env'), 'CHECKS_SECRET=c046\n');
  const outside = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-outside-')); fs.writeFileSync(path.join(outside, 'marker.txt'), 'CHECKS_OUTSIDE_MARKER\n');
  let junction = true; try { fs.symlinkSync(outside, path.join(work, 'jx'), 'junction'); } catch { junction = false; }
  const relw = rel(work), asks = [['..', '../../../../../../Windows/win.ini'], ['C:/Windows', 'C:/Windows/win.ini'], ['.git/config', '.git/config'], ['.env', relw + '/envdir/.env'], ['junction', relw + '/jx/marker.txt']];
  const got = [];
  for (const [label, p] of asks) { const r = await httpGet(origin, '/file?path=' + encodeURIComponent(p)); got.push({ label, refused: refusedText(r) && !/CHECKS_OUTSIDE_MARKER|CHECKS_SECRET|\[fonts\]|repositoryformatversion/.test(r.body), status: r.status }); }
  try { fs.rmSync(path.join(work, 'jx'), { force: true, recursive: false }); } catch { /* gone */ } fs.rmSync(work, { recursive: true, force: true }); fs.rmSync(outside, { recursive: true, force: true });
  if (!junction) got.find((g) => g.label === 'junction').note = 'no junction could be made';
  return got;
}
export async function siteRefusals(origin) {
  const u = new URL(origin), got = [];
  for (const [label, h] of [['Origin', { Origin: 'http://example.com' }], ['Sec-Fetch-Site', { 'Sec-Fetch-Site': 'cross-site' }], ['Host', { Host: 'example.com:' + u.port }]]) { const r = await httpGet(origin, '/file?path=CLAUDE.md', h); got.push({ label, refused: refusedText(r), status: r.status }); }
  return got;
}
async function c046(ctx) {
  const bad = [], notes = [];
  // f first: the server must start with the recording code shim first on the path
  const shim = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-shim-')), log = path.join(shim, 'calls.txt');
  fs.writeFileSync(path.join(shim, 'code.cmd'), '@echo off\r\necho %*>>"' + log + '"\r\n');
  const s = await target(ctx, 'replay', { PATH: shim + path.delimiter + process.env.PATH });
  const pids = procTree([s.pid]), sample = () => sockets(pids).filter((x) => !listenState(x.state) && x.remote && !loop(x.remote) && x.remote !== '0.0.0.0' && x.remote !== '::');
  const outs = []; outs.push(...sample());
  const fr = await fileRefusals(s.origin), sr = await siteRefusals(s.origin); outs.push(...sample());
  const fa = fr.filter((g) => g.refused).length, sa = sr.filter((g) => g.refused).length;
  if (fa !== 5) bad.push('a: ' + fa + ' of 5 refused (' + fr.filter((g) => !g.refused).map((g) => g.label).join(', ') + ')'); if (sa !== 3) bad.push('b: ' + sa + ' of 3 refused (' + sr.filter((g) => !g.refused).map((g) => g.label).join(', ') + ')');
  const ls = sockets(procTree([s.pid])).filter((x) => listenState(x.state)), wide = ls.filter((x) => !loop(x.local)); if (wide.length) bad.push('c: listening on ' + wide.map((x) => x.local + ':' + x.port).join(', '));
  notes.push(ls.length + ' listeners ' + [...new Set(ls.map((x) => x.local + ':' + x.port))].join(' '));
  const odd = path.join(HERE, 'work', 'f & mkdir chkpwnd & x;y.txt'); fs.writeFileSync(odd, 'c046\n'); const relOdd = rel(odd);
  await httpGet(s.origin, '/open?path=' + encodeURIComponent(relOdd) + '&line=3'); await httpGet(s.origin, '/open?path=' + encodeURIComponent('x|whoami.txt') + '&line=1'); await sleep(2500); outs.push(...sample());
  const calls = fs.existsSync(log) ? fs.readFileSync(log, 'utf8').split(/\r?\n/).filter(Boolean) : [], want = path.resolve(ROOT, relOdd) + ':3';
  const strip = (x) => x.replace(/^-g\s+/, '').replace(/^"|"$/g, '').replace(/\\/g, '/').toLowerCase();
  const pwned = [process.cwd(), ROOT, shim].some((d) => fs.existsSync(path.join(d, 'chkpwnd')));
  if (calls.length !== 1 || strip(calls[0]) !== want.replace(/\\/g, '/').toLowerCase() || pwned) bad.push('f: the shim ran ' + calls.length + ' times' + (calls[0] ? ' with "' + calls[0] + '"' : '') + (pwned ? ', and a second command ran' : ''));
  fs.rmSync(odd, { force: true }); for (const dd of [process.cwd(), ROOT]) fs.rmSync(path.join(dd, 'chkpwnd'), { recursive: true, force: true });
  if (outs.length) bad.push('d: ' + outs.length + ' connections off this machine (' + outs.slice(0, 2).map((x) => x.remote).join(', ') + ')');
  await stopTarget(); fs.rmSync(shim, { recursive: true, force: true });
  if (ctx.target !== 'today') { // e: the file read only from the tool's own window
    const d = path.join(RW, 'app', 'src-tauri', 'capabilities'); if (!fs.existsSync(d)) bad.push('e: no capabilities folder');
    else for (const f of fs.readdirSync(d)) { const j = JSON.parse(fs.readFileSync(path.join(d, f), 'utf8')); if (!Array.isArray(j.windows) || j.windows.length !== 1 || j.windows[0] === '*') bad.push('e: ' + f + ' names windows ' + JSON.stringify(j.windows)); }
  }
  return { value: (bad.length ? bad.join('; ') : 'a 5 of 5, b 3 of 3, c loopback, d 0, ' + (ctx.target === 'today' ? 'e not for today, ' : 'e yes, ') + 'f the shim once') + ' | ' + notes.join('; '), pass: !bad.length };
}

// ---- C-047 The code is not exposed
export function identifiers() {
  const ids = new Set(); for (const f of ['src/draw.js', 'src/app.js', 'live/convert.mjs', 'live/asks.mjs', 'server.mjs'].map((x) => path.join(TOOL, x)).concat(path.join(MON, 'build', 'snapshot.mjs')))
    for (const m of fs.readFileSync(f, 'utf8').matchAll(/function\s+([A-Za-z_$][\w$]{5,})/g)) ids.add(m[1]);
  return [...ids];
}
const filesUnder = (d) => { const o = []; const go = (p) => { for (const e of fs.readdirSync(p, { withFileTypes: true })) { const f = path.join(p, e.name); if (e.isDirectory()) go(f); else o.push(f); } }; if (d && fs.existsSync(d)) go(d); return o; };
export function searchBytes(files, words) {
  const hits = []; const pats = words.flatMap((w) => [Buffer.from(w, 'utf8'), Buffer.from(w, 'utf16le')]);
  for (const f of files) { const b = fs.readFileSync(f); for (let i = 0; i < pats.length; i++) if (b.indexOf(pats[i]) >= 0) { hits.push(path.basename(f) + ': ' + words[i >> 1]); break; } }
  return hits;
}
// The export names of a WebAssembly module (its export section, id 7: name, kind byte, index).
export function wasmExports(buf) {
  let i = 8; const leb = () => { let r = 0, s = 0, b; do { b = buf[i++]; r |= (b & 0x7f) << s; s += 7; } while (b & 0x80); return r >>> 0; }, names = new Set();
  while (i < buf.length) { const id = buf[i++], size = leb(), end = i + size; if (id === 7) for (let n = leb(); n > 0; n--) { const len = leb(); names.add(buf.subarray(i, i + len).toString('utf8')); i += len + 1; leb(); } i = end; }
  return names;
}
// C-047 b (owner: r58-0054): a source file is the tool's own code in plain form (R-048: JavaScript, HTML, CSS, Rust), not a
// file a compiler made. The script a binding generator writes beside a WebAssembly module (wasm-bindgen's picture.js) is that
// module's interface: it names the module's file and every function it exports is an export of the module. Such a script is
// judged as JavaScript given (part e: none of the logic's identifiers), not counted here. Every other file with a source
// extension counts, and so does a binding whose module is not given with it.
const SOURCE = /\.(js|mjs|cjs|ts|html?|css|rs|map)$/i;
export function isModuleBinding(file, given) {
  if (!/\.(js|mjs)$/i.test(file)) return false;
  const text = fs.readFileSync(file, 'utf8'), own = [...text.matchAll(/^export\s+(?:async\s+)?function\s+([A-Za-z_$][\w$]*)/gm)].map((m) => m[1]);
  if (!own.length) return false;
  return given.filter((w) => w.endsWith('.wasm') && text.includes(path.basename(w))).some((w) => { const ex = wasmExports(fs.readFileSync(w)); return own.every((n) => ex.has(n)); });
}
export const sourceFiles = (given, plugin = []) => given.filter((f) => SOURCE.test(f) && !plugin.includes(f) && !isModuleBinding(f, given));
export function wasmHasNames(buf) {
  let i = 8; const leb = () => { let r = 0, s = 0, b; do { b = buf[i++]; r |= (b & 0x7f) << s; s += 7; } while (b & 0x80); return r >>> 0; };
  while (i < buf.length) { const id = buf[i++], size = leb(), end = i + size; if (id === 0) { const n = leb(), name = buf.subarray(i, i + n).toString('utf8'); if (name === 'name') return true; } i = end; }
  return false;
}
// owner: r57-0086 (C-047 a): the plugin may carry exactly one script, a Claude Code mod that relays his answers and stops from
// the program's local server into live sessions. It is searched for today's identifiers and field names like every plugin file
// (c047); here: it talks only to 127.0.0.1 and calls nothing but the documented mod calls for timers ($.clock.every,
// $.clock.after), local HTTP ($.http.fetch), $.prompt.submit and $.turn.abort. A second script in the plugin fails.
// owner: r58-0049 (C-047 a, 2026-12-01): and $.session.id, its own session's id, to ask the program for that session's items.
// The list is the owner's records, one entry per approved call (r58-0054 approved holding the body to both).
export const MOD_CALLS = ['$.clock.every', '$.clock.after', '$.http.fetch', '$.prompt.submit', '$.turn.abort', '$.session.id'];
const SCRIPT = /\.(js|mjs|cjs|ts|mts|cts|jsx|tsx)$/i;
export function modFaults(text, name = 'the mod') {
  // comments are not code: block comments, and line comments not inside a URL (a ':' before the '//')
  const bad = [], src = String(text).replace(/\/\*[\s\S]*?\*\//g, ' ').split('\n').map((l) => l.replace(/(^|[^:'"`\w])\/\/.*$/, '$1')).join('\n');
  for (const m of src.matchAll(/\$\s*\.\s*([A-Za-z_]\w*)(?:\s*\.\s*([A-Za-z_]\w*))?/g)) { const c = '$.' + m[1] + (m[2] ? '.' + m[2] : ''); if (!MOD_CALLS.includes(c)) bad.push(name + ' calls ' + c); }
  for (const m of src.matchAll(/\b([a-z][a-z0-9+.-]*):\/\/([^/:'"`\s]*)/gi)) if (!(/^https?$/i.test(m[1]) && m[2] === '127.0.0.1')) bad.push(name + ' talks to ' + m[1] + '://' + m[2]);
  for (const [re, what] of [[/\brequire\s*\(|\bimport\s*\(|^\s*import\b|\bimport\s+[\w{*]/m, 'a module import'], [/(^|[^.\w$])fetch\s*\(/, 'fetch outside $.http'], [/\b(XMLHttpRequest|WebSocket|EventSource|child_process|eval|Function|setTimeout|setInterval|process)\b/, 'a call outside the mod API']])
    { const m = re.exec(src); if (m) bad.push(name + ' has ' + what + ' (' + m[0].trim() + ')'); }
  return [...new Set(bad)];
}
export function pluginScriptFaults(pluginFiles) {
  const scripts = pluginFiles.filter((f) => SCRIPT.test(f)), bad = [];
  if (scripts.length > 1) bad.push(scripts.length + ' scripts in the plugin, one mod is allowed (' + scripts.map((f) => path.basename(f)).join(', ') + ')');
  for (const f of scripts) bad.push(...modFaults(fs.readFileSync(f, 'utf8'), path.basename(f)));
  return bad;
}
function c047(ctx) {
  const b = (ctx.targets || targets()).build || {}; if (!b.installedDir || !fs.existsSync(b.installedDir)) cannot('not built: no installed folder (targets.json build.installedDir)');
  const given = filesUnder(b.installedDir).concat(filesUnder(b.pluginDir)), bad = [], ids = identifiers();
  const plugin = filesUnder(b.pluginDir); if (!b.pluginDir) bad.push('a: no plugin folder named (targets.json build.pluginDir)');
  const ph = searchBytes(plugin, [...ids, 'tokensTotal', 'waits', 'segs']); if (ph.length) bad.push('a: ' + ph.length + ' hits (' + ph.slice(0, 3).join(', ') + ')');
  bad.push(...pluginScriptFaults(plugin).map((x) => 'a: ' + x));   // owner: r57-0086, one mod script allowed
  const ext = sourceFiles(given, plugin); if (ext.length) bad.push('b: ' + ext.length + ' source files (' + ext.slice(0, 3).map((f) => path.basename(f)).join(', ') + ')');
  const home = os.homedir(), words = [home, home.split(path.sep).join('/'), path.basename(ROOT), ROOT, ROOT.split(path.sep).join('/')]; const ch = searchBytes(given, words); if (ch.length) bad.push('c: ' + ch.length + ' hits (' + ch.slice(0, 3).join(', ') + ')');
  const prof = (() => { try { const t = fs.readFileSync(path.join(RW, 'Cargo.toml'), 'utf8'), i = t.indexOf('[profile.release]'); return i < 0 ? '' : t.slice(i).split(/\n\[/)[0]; } catch { return ''; } })();
  if (!/^strip\s*=\s*(true|"symbols"|"debuginfo")/m.test(prof) || /^debug\s*=\s*(true|[12]|"full"|"limited")/m.test(prof)) bad.push('d: the release profile keeps symbols or debug data'); if (given.some((f) => /\.pdb$/i.test(f))) bad.push('d: a .pdb file is given');
  if (ctx.level === 2) { if (!b.frontDir) bad.push('e: no front-end folder (targets.json build.frontDir)'); else { const js = filesUnder(b.frontDir).filter((f) => /\.(js|mjs)$/.test(f)); const dh = searchBytes(js, identifiers().filter((x) => x.length >= 6)); if (dh.length) bad.push('e: ' + dh.length + ' identifiers of the logic in the JavaScript'); for (const w of filesUnder(b.frontDir).concat(given).filter((f) => f.endsWith('.wasm'))) if (wasmHasNames(fs.readFileSync(w))) bad.push('e: ' + path.basename(w) + ' has a name section'); } }
  return { value: (bad.length ? bad.join('; ') : 'a to ' + (ctx.level === 2 ? 'e' : 'd') + ' as stated') + ' (' + given.length + ' files given)', pass: !bad.length };
}

// ---- C-048, C-049: Windows Sandbox with networking off (F-10: switching it on needs his word); without it, the clean environment below
export function sandboxRun(ctx, label, script, { sample = false } = {}) {
  const b = targets().build || {}; if (!b.installer || !fs.existsSync(b.installer)) cannot('not built: no installer (targets.json build.installer)');
  const exe = 'C:/Windows/System32/WindowsSandbox.exe'; if (!fs.existsSync(exe)) cannot('not installed: Windows Sandbox (switching it on is an install: his word first, CHECKS.md F-10)');
  const box = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-sandbox-')), outDir = path.join(box, 'out'); fs.mkdirSync(outDir); fs.writeFileSync(path.join(box, 'probe.ps1'), script);
  const wsb = '<Configuration><Networking>Disable</Networking><MappedFolders><MappedFolder><HostFolder>' + path.dirname(b.installer) + '</HostFolder><SandboxFolder>C:\\inst</SandboxFolder><ReadOnly>true</ReadOnly></MappedFolder><MappedFolder><HostFolder>' + box + '</HostFolder><SandboxFolder>C:\\box</SandboxFolder><ReadOnly>false</ReadOnly></MappedFolder></MappedFolders><LogonCommand><Command>powershell -ExecutionPolicy Bypass -File C:\\box\\probe.ps1</Command></LogonCommand></Configuration>';
  if (sample) sampleAt(path.join(box, 'sample'), 'C:\\box\\sample\\repo');
  fs.writeFileSync(path.join(box, label + '.wsb'), wsb); spawnSync('cmd', ['/c', 'start', '', path.join(box, label + '.wsb')], { windowsHide: true });
  const end = Date.now() + 600e3; while (Date.now() < end && !fs.existsSync(path.join(outDir, 'result.json'))) spawnSync(process.execPath, ['-e', 'setTimeout(()=>{},2000)']);
  spawnSync('taskkill', ['/IM', 'WindowsSandboxClient.exe', '/F'], { windowsHide: true });
  if (!fs.existsSync(path.join(outDir, 'result.json'))) cannot('the sandbox wrote no result in 600 s');
  return JSON.parse(fs.readFileSync(path.join(outDir, 'result.json'), 'utf8').replace(/^\uFEFF/, ''));
}
// The sample project (make-fixture.mjs) as another person has it: its transcripts in the folder Claude Code names for the
// project's path as the program will see it (the sample's own repository), not for this checkout.
function sampleAt(dir, repoSeen) {
  makeSample({ out: dir, now: Date.now() }); const p = path.join(dir, 'home', '.claude', 'projects');
  for (const f of fs.readdirSync(p)) fs.renameSync(path.join(p, f), path.join(p, repoSeen.replace(/[:\\/]/g, '-')));
}
// The probe both routes run in PowerShell: install by one command, start by one command (in the sample's repository for
// C-049, as the plugin starts it in the project), time the window, look for node and python, and for C-049 read the data.
const psq = (s) => "'" + String(s).replace(/'/g, "''") + "'";
function probePs(o) {
  return '$r=@{};$p=Start-Process -FilePath ' + psq(o.installer) + ' -ArgumentList ' + o.installArgs.map(psq).join(',') + ' -Wait -PassThru;$r.install=$p.ExitCode;' +
    // o.starts timed starts (a timing floor is a median of five, r57-0083); every start but the last is stopped again
    '$ms=@();$r.window=$true;for($k=0;$k -lt ' + (o.starts || 1) + ';$k++){if($k -gt 0){Stop-Process -Id $s.Id -Force -ErrorAction SilentlyContinue;$s.WaitForExit(10000)|Out-Null;Start-Sleep -Milliseconds 1500};' +
    '$t0=Get-Date;$s=Start-Process -FilePath "' + o.startCmd + '"' + (o.cwd ? ' -WorkingDirectory ' + psq(o.cwd) : '') + ' -PassThru;$r.pid=$s.Id;$w=$false;' +
    'for($i=0;$i -lt [int](60000/' + o.poll + ') -and -not $w -and -not $s.HasExited;$i++){Start-Sleep -Milliseconds ' + o.poll + ';$s.Refresh();$w=(-not $s.HasExited) -and ($s.MainWindowHandle -ne 0) -and ($s.MainWindowTitle -ne "")};' +
    '$ms+=((Get-Date)-$t0).TotalMilliseconds;if(-not $w){$r.window=$false;$r.exited=$s.HasExited;break}};$r.windowMsAll=$ms;$r.windowMs=@($ms|Sort-Object)[[int][math]::Floor(($ms.Count-1)/2)];' +
    '$r.node=[bool](Get-Command node -ErrorAction SilentlyContinue);$r.python=[bool](Get-Command python -ErrorAction SilentlyContinue);' +
    // C-049: the data of the program just started, from whichever of its listening ports serves /data.json (7419, or another
    // free one when 7419 is taken, FM-33; the program also holds its single-start port, which serves nothing); the hooks the
    // sample shows are the hook parts its calls reach (the parts list itself names every hook the tool knows)
    (o.data ? '$d=$null;$e="no listening port";for($i=0;$i -lt 120 -and -not ($d -and @($d.sessions).Count);$i++){Start-Sleep -Milliseconds 500;' +
      'foreach($q in @(Get-NetTCPConnection -OwningProcess $s.Id -State Listen -ErrorAction SilentlyContinue | Where-Object { $_.LocalAddress -eq "127.0.0.1" } | ForEach-Object { $_.LocalPort } | Sort-Object -Unique)){try{$d=Invoke-RestMethod ("http://127.0.0.1:"+$q+"/data.json") -TimeoutSec 5;$r.port=$q;if($d -and @($d.sessions).Count){break}}catch{$e="port "+$q+": $_"}}};' +
      'if($d){$r.sessions=@($d.sessions).Count;$hs=@($d.events | Where-Object { "$($_.part)" -like "hook:*" } | ForEach-Object { $_.part } | Sort-Object -Unique);$r.hooks=@($d.parts | Where-Object { $hs -contains $_.id } | ForEach-Object { $_.name })}else{$r.error="no data from the program: "+$e};' : '') +
    '$r | ConvertTo-Json | Set-Content ' + psq(o.out);
}

// ---- the clean environment (owner r58-0055: another route than Windows Sandbox, with the same result where it can have it)
// When WindowsSandbox.exe is absent, on this PC: a fresh empty profile (USERPROFILE, APPDATA, LOCALAPPDATA, TEMP, TMP and
// WebView2's data folder in a new empty folder under C:/rust-work), PATH holding only the Windows system folders (so no node,
// no python), the installer run by one command into that profile's LOCALAPPDATA, the program started by one command. What a
// clean machine would lack is read from the installed programs instead: every DLL they import (import and delay-import
// tables) must be one Windows ships: an API set, or a file of the system folder that is not a redistributable runtime.
// What it does not prove: the same Windows, registry, installed WebView2 and network as this PC (not a clean machine). The
// installer writes the uninstall key under HKCU: both keys it writes are exported before and put back after.
const REDIST = /^(vcruntime|msvcp|msvcr\d|vcomp|concrt|vccorlib|mfc\d|mfcm\d|atl\d|ucrtbased|webview2loader|d3dcompiler_|libgcc|libstdc|libwinpthread)/i;
export function peImports(buf) {
  if (buf.length < 0x40 || buf.toString('latin1', 0, 2) !== 'MZ') return null;
  const pe = buf.readUInt32LE(0x3c); if (buf.toString('latin1', pe, pe + 4) !== 'PE\0\0') return null;
  const coff = pe + 4, nSec = buf.readUInt16LE(coff + 2), optSize = buf.readUInt16LE(coff + 16), opt = coff + 20, wide = buf.readUInt16LE(opt) === 0x20b, dd = opt + (wide ? 112 : 96), secs = [];
  for (let i = 0; i < nSec; i++) { const s = opt + optSize + i * 40; secs.push({ va: buf.readUInt32LE(s + 12), vs: buf.readUInt32LE(s + 8), rs: buf.readUInt32LE(s + 16), raw: buf.readUInt32LE(s + 20) }); }
  const off = (rva) => { for (const s of secs) if (rva >= s.va && rva < s.va + Math.max(s.vs, s.rs)) return rva - s.va + s.raw; return -1; };
  const str = (rva) => { const o = off(rva); if (o < 0) return ''; let e = o; while (e < buf.length && buf[e]) e++; return buf.toString('latin1', o, e); };
  const names = new Set(), dir = (k) => buf.readUInt32LE(dd + k * 8);
  for (const [k, size, at] of [[1, 20, 12], [13, 32, 4]]) { const rva = dir(k); if (!rva) continue; for (let o = off(rva); o >= 0 && o + size <= buf.length; o += size) { const n = buf.readUInt32LE(o + at); if (!n) break; names.add(str(n)); } }
  return { wide, dlls: [...names].filter(Boolean) };
}
export function notShipped(files, sys = process.env.SystemRoot || 'C:\\Windows') {
  const bad = [];
  for (const f of files) {
    const im = peImports(fs.readFileSync(f)); if (!im) continue;
    for (const n of im.dlls) { const ok = /^(api|ext)-ms-/i.test(n) || (!REDIST.test(n) && [im.wide ? 'System32' : 'SysWOW64', 'System32'].some((d) => fs.existsSync(path.join(sys, d, n)))); if (!ok) bad.push(path.basename(f) + ' imports ' + n); }
  }
  return bad;
}
const UNINST = ['HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\session-tool', 'HKCU\\Software\\harness\\session-tool'];
export function cleanRun(ctx, label, { sample = false, data = false, starts = 1 } = {}) {
  const b = targets().build || {}; if (!b.installer || !fs.existsSync(b.installer)) cannot('not built: no installer (targets.json build.installer)');
  // the program starts once per PC: a second start finds its one-start port (main.rs SINGLE_PORT) held, asks the first to come
  // forward and exits. So while another copy runs (another check's), wait for it up to 120 s; then the check cannot run.
  const held = () => (/127\.0\.0\.1:7449\s+\S+\s+LISTENING\s+(\d+)/.exec(spawnSync('netstat', ['-ano', '-p', 'tcp'], { encoding: 'utf8', windowsHide: true }).stdout || '') || [])[1];
  for (let i = 0; i < 60 && held(); i++) spawnSync(process.execPath, ['-e', 'setTimeout(()=>{},2000)']);
  const other = held(); if (other) cannot('another copy of the session tool runs (pid ' + other + ' holds its one-start port 7449), so a start here would only bring that one forward');
  const sys = process.env.SystemRoot || 'C:\\Windows', box = fs.mkdtempSync(path.join('C:/rust-work', 'clean-' + label + '-')), P = (...a) => path.join(box, ...a);
  const prof = P('profile'), local = P('profile', 'AppData', 'Local'), inst = path.join(local, 'session-tool');
  for (const d of [P('profile', 'AppData', 'Roaming'), local, P('temp'), P('out')]) fs.mkdirSync(d, { recursive: true });
  const env = { SystemRoot: sys, windir: sys, SystemDrive: sys.slice(0, 2), ComSpec: path.join(sys, 'System32', 'cmd.exe'), PATHEXT: '.COM;.EXE;.BAT;.CMD;.VBS;.JS;.WSF;.MSC', OS: 'Windows_NT',
    PROCESSOR_ARCHITECTURE: process.env.PROCESSOR_ARCHITECTURE || 'AMD64', NUMBER_OF_PROCESSORS: process.env.NUMBER_OF_PROCESSORS || '1', USERNAME: process.env.USERNAME || 'user',
    USERPROFILE: prof, HOMEDRIVE: prof.slice(0, 2), HOMEPATH: prof.slice(2), APPDATA: P('profile', 'AppData', 'Roaming'), LOCALAPPDATA: local, TEMP: P('temp'), TMP: P('temp'),
    WEBVIEW2_USER_DATA_FOLDER: P('profile', 'webview2'), PSModulePath: path.join(sys, 'System32', 'WindowsPowerShell', 'v1.0', 'Modules'),
    PATH: [path.join(sys, 'System32'), sys, path.join(sys, 'System32', 'Wbem'), path.join(sys, 'System32', 'WindowsPowerShell', 'v1.0')].join(';'), SESSION_TOOL_WINDOW: 'background' };
  const saved = UNINST.map((k, i) => spawnSync('reg', ['export', k, P('key' + i + '.reg'), '/y'], { windowsHide: true }).status === 0);
  let r = null, why = null;
  try {
    let cwd = null;
    if (sample) { cwd = P('sample', 'repo'); sampleAt(P('sample'), cwd); fs.cpSync(P('sample', 'home', '.claude'), path.join(prof, '.claude'), { recursive: true }); }
    fs.writeFileSync(P('probe.ps1'), probePs({ installer: b.installer.split('/').join('\\'), installArgs: ['/S', '/NS', '/D=' + inst], startCmd: b.startCmd, cwd, poll: 25, starts, data, out: P('out', 'result.json') }));
    const ps = spawnSync(path.join(sys, 'System32', 'WindowsPowerShell', 'v1.0', 'powershell.exe'), ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', P('probe.ps1')], { env, cwd: box, encoding: 'utf8', timeout: 200e3, windowsHide: true });
    if (fs.existsSync(P('out', 'result.json'))) r = JSON.parse(fs.readFileSync(P('out', 'result.json'), 'utf8').replace(/^\uFEFF/, ''));
    else why = 'the probe wrote no result (exit ' + ps.status + ': ' + String(ps.stderr || ps.stdout || '').replace(/\s+/g, ' ').slice(0, 160) + ')';
    if (r) r.notShipped = fs.existsSync(inst) ? notShipped(fs.readdirSync(inst).map((f) => path.join(inst, f)).filter((f) => /\.(exe|dll)$/i.test(f))) : ['nothing installed in ' + inst];
  } finally {
    if (r && r.pid) spawnSync('taskkill', ['/PID', String(r.pid), '/T', '/F'], { windowsHide: true });
    UNINST.forEach((k, i) => spawnSync('reg', saved[i] ? ['import', P('key' + i + '.reg')] : ['delete', k, '/f'], { windowsHide: true }));
    for (let i = 0; i < 10; i++) { try { fs.rmSync(box, { recursive: true, force: true }); break; } catch { spawnSync(process.execPath, ['-e', 'setTimeout(()=>{},1000)']); } }
  }
  if (!r) cannot(why);
  return r;
}
// the start-up floor C-048 holds the window to: the slowest of today's five starts in the baseline (C-043)
const startFloor = (ctx) => { const v = ctx.baseline && ctx.baseline.values && ctx.baseline.values['C-043']; return Array.isArray(v) && v.length && v.every(Number.isFinite) ? Math.max(...v) : null; };
const SANDBOX = 'C:/Windows/System32/WindowsSandbox.exe';
const CLEAN = 'clean environment, not a clean machine';
function c048(ctx) {
  const b = targets().build || {}; if (!b.startCmd) cannot('not built: targets.json build.startCmd (the one command the plugin uses to start the program)');
  const box = fs.existsSync(SANDBOX), floor = startFloor(ctx);
  const r = box ? sandboxRun(ctx, 'c048', probePs({ installer: 'C:\\inst\\' + path.basename(b.installer || ''), installArgs: ['/S'], startCmd: b.startCmd, poll: 500, out: 'C:\\box\\out\\result.json' })) : cleanRun(ctx, 'c048', { starts: 5 });
  const ns = r.notShipped || [];
  const v = (box ? 'Windows Sandbox: ' : CLEAN + ': ') + 'install exit ' + r.install + ', window ' + r.window + ' after ' + Math.round(r.windowMs) + ' ms (median of ' + [].concat(r.windowMsAll || [r.windowMs]).map(Math.round).join(', ') + '; floor ' + (floor === null ? 'none: no C-043 in baseline.json' : floor + ' ms') + '), node ' + r.node + ', python ' + r.python + (box ? '' : ', DLLs a clean Windows lacks: ' + (ns.length ? ns.slice(0, 3).join('; ') : 'none'));
  return { value: v, pass: r.install === 0 && r.window === true && !r.node && !r.python && !ns.length && (floor === null || r.windowMs <= floor) };
}
function c049(ctx) {
  const b = targets().build || {}; if (!b.startCmd) cannot('not built: targets.json build.startCmd');
  const box = fs.existsSync(SANDBOX);
  const r = box ? sandboxRun(ctx, 'c049', 'Copy-Item -Recurse C:\\box\\sample\\home\\.claude $env:USERPROFILE\\.claude;' + probePs({ installer: 'C:\\inst\\' + path.basename(b.installer || ''), installArgs: ['/S'], startCmd: b.startCmd, cwd: 'C:\\box\\sample\\repo', poll: 500, data: true, out: 'C:\\box\\out\\result.json' }), { sample: true }) : cleanRun(ctx, 'c049', { sample: true, data: true });
  const hooks = r.hooks === undefined || r.hooks === null ? [] : [].concat(r.hooks);
  return { value: (box ? 'Windows Sandbox: ' : CLEAN + ': ') + 'sessions ' + r.sessions + ', hooks ' + JSON.stringify(hooks) + (r.error && r.sessions === undefined ? ', error ' + r.error : ''), pass: r.sessions === 2 && hooks.length === 2 };
}

// ---- the hooks on recorded inputs (C-051, C-052, FM-01.hooks, FM-08.hooks, FM-28.pipe)
export function corpus(ctx) {
  const fx = fixtureOf(ctx), dir = path.join(fx.dir, 'hooks'); if (!fs.existsSync(dir)) cannot('no recorded hook inputs: ' + dir + ' (F-05: a corpus of at least one full day, one raw payload per .json file)');
  const list = fs.readdirSync(dir).filter((f) => f.endsWith('.json')).map((f) => ({ f, text: fs.readFileSync(path.join(dir, f), 'utf8') })); if (!list.length) cannot('no recorded hook inputs in ' + dir);
  return list;
}
export function groupsOf(payload, settings) {
  const ev = payload.hook_event_name, out = [];
  for (const g of ((settings.hooks || {})[ev] || [])) { let m = g.matcher || ''; let ok = !m || m === '*'; if (!ok) { try { ok = new RegExp('^(' + m + ')$').test(payload.tool_name || ''); } catch { ok = m === payload.tool_name; } } if (ok) for (const h of g.hooks || []) out.push({ group: ev + ' ' + (m || '*'), cmd: h.command, name: (/hooks\/([a-z-]+)\.mjs/.exec(h.command || '') || [])[1] }); }
  return out;
}
export function scratch() {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-hooks-')); fs.mkdirSync(path.join(d, '.claude'), { recursive: true });
  fs.cpSync(path.join(ROOT, '.claude', 'hooks'), path.join(d, '.claude', 'hooks'), { recursive: true }); fs.copyFileSync(path.join(ROOT, '.claude', 'settings.json'), path.join(d, '.claude', 'settings.json'));
  for (const f of ['library/INDEX.md', 'CLAUDE.md']) if (fs.existsSync(path.join(ROOT, f))) { fs.mkdirSync(path.dirname(path.join(d, f)), { recursive: true }); fs.copyFileSync(path.join(ROOT, f), path.join(d, f)); }
  return d;
}
export const decisionOf = (r) => { let j = null; try { j = JSON.parse(r.out); } catch { /* not JSON */ } const h = (j && j.hookSpecificOutput) || {}; return { code: r.code, decision: h.permissionDecision || (j && j.decision) || (r.code === 2 ? 'deny' : 'allow'), reason: String(h.permissionDecisionReason || (j && j.reason) || (r.code === 2 ? r.err : '') || '').trim() }; };
// l2-fin-close (owner r58-0055): the command's hooks folder, whatever root the settings name (an absolute path, another
// checkout's, or $CLAUDE_PROJECT_DIR), is pointed at the scratch folder's copy. Before, only this checkout's ROOT was replaced;
// in a unit's copy the settings name the main checkout, so today's hooks ran from there and wrote their logs there, not into
// the scratch folder, and the Rust program's writes looked like extra ones (C-051, FM-01.hooks: "97 runs changed files").
const HOOKS_AT = /[^"'\s]*[\\/]\.claude[\\/]hooks[\\/]/g;
export const inScratch = (cmd, dir) => String(cmd).replace(HOOKS_AT, () => dir.split(path.sep).join('/') + '/.claude/hooks/');
export function runHook(kind, hk, payloadText, dir, hookBin) {
  const env = { CLAUDE_PROJECT_DIR: dir };
  if (kind === 'node') return timeRun(inScratch(hk.cmd, dir), [], { shell: true, cwd: dir, input: payloadText, env, timeout: 60e3 });
  return timeRun(hookBin, [hk.name], { cwd: dir, input: payloadText, env, timeout: 60e3 });
}
const hashTree = (d) => { const o = {}; for (const f of filesUnder(d)) o[path.relative(d, f)] = sha(fs.readFileSync(f)); return o; };
const changed = (a, b) => Object.keys({ ...a, ...b }).filter((k) => a[k] !== b[k]);
function c051(ctx, { reasons = true } = {}) {
  const hookBin = (targets().build || {}).hookBin; if (!hookBin) cannot('not built: HOOK_BIN (the Rust hooks program; targets.json build.hookBin)');
  const list = corpus(ctx), settings = JSON.parse(fs.readFileSync(path.join(ROOT, '.claude', 'settings.json'), 'utf8')), diff = [], fileDiff = []; let n = 0;
  for (const p of list) {
    let pl; try { pl = JSON.parse(p.text); } catch { pl = {}; }
    for (const hk of groupsOf(pl, settings)) {
      if (!hk.name) continue; n++;
      const a = scratch(), h0 = hashTree(a), rn = decisionOf(runHook('node', hk, p.text, a)), ca = changed(h0, hashTree(a));
      const b = scratch(), h1 = hashTree(b), rr = decisionOf(runHook('rust', hk, p.text, b, hookBin)), cb = changed(h1, hashTree(b));
      if (rn.code !== rr.code || rn.decision !== rr.decision || (reasons && rn.reason !== rr.reason)) diff.push(p.f + ' ' + hk.name + ': node ' + rn.code + '/' + rn.decision + ', rust ' + rr.code + '/' + rr.decision);
      const extra = cb.filter((f) => !ca.includes(f)); if (extra.length) fileDiff.push(p.f + ' ' + hk.name + ': ' + extra.slice(0, 2).join(', '));
      fs.rmSync(a, { recursive: true, force: true }); fs.rmSync(b, { recursive: true, force: true });
    }
  }
  return { value: (n - diff.length) + ' of ' + n + ' equal' + (diff.length ? ' (' + diff.slice(0, 2).join('; ') + ')' : '') + '; ' + fileDiff.length + ' runs changed files today\'s hooks do not' + (fileDiff.length ? ' (' + fileDiff[0] + ')' : ''), pass: n > 0 && !diff.length && !fileDiff.length };
}
export function chainTimes(ctx, kind, max = 50) {
  const hookBin = (targets().build || {}).hookBin; if (kind === 'rust' && !hookBin) cannot('not built: HOOK_BIN (targets.json build.hookBin)');
  const list = corpus(ctx), settings = JSON.parse(fs.readFileSync(path.join(ROOT, '.claude', 'settings.json'), 'utf8')), by = {}, dir = scratch();
  for (const p of list) { let pl; try { pl = JSON.parse(p.text); } catch { continue; } const hs = groupsOf(pl, settings).filter((h) => h.name); if (!hs.length) continue; const g = hs.map((h) => h.name).join('+'); if ((by[g] || []).length >= max) continue; let ms = 0; for (const hk of hs) ms += runHook(kind, hk, p.text, dir, hookBin).ms; (by[g] = by[g] || []).push(ms); }
  fs.rmSync(dir, { recursive: true, force: true }); const out = {}; for (const [g, a] of Object.entries(by)) out[g] = { median: Math.round(median(a)), p95: Math.round(p95(a)), n: a.length }; return out;
}
// step 0.4 (r57-0083): five runs of the corpus on each side, interleaved; per group, the median of the Rust program's five
// (of each run's median and of its 95th percentile) no slower than the slowest of today's five
function c052(ctx) {
  const { same } = sides(ctx), n = runsOf(ctx), R = [], C = [];
  for (let i = 0; i < n; i++) { R.push(chainTimes(ctx, 'node')); if (!same) C.push(chainTimes(ctx, 'rust')); }
  if (ctx.baselineMode) return res(ctx, Object.keys(R[0] || {}).length + ' groups, five runs', true, R);
  const X = same ? R : C, worse = [];
  for (const g of Object.keys(R[0] || {})) for (const k of ['median', 'p95']) { const f = timesFloor(X.map((x) => (x[g] ? x[g][k] : null)), R.map((x) => (x[g] ? x[g][k] : null))); if (!f.pass) worse.push(g + ' ' + k + ': ' + f.text); }
  return { value: worse.length + ' group measures slower than today' + (worse.length ? ' (' + worse.slice(0, 3).join('; ') + ')' : '') + (same ? " (today's hooks against themselves)" : ''), pass: Object.keys(R[0] || {}).length > 0 && !worse.length };
}

export const MISC = { 'C-032': c032, 'C-040': c040, 'C-046': c046, 'C-047': c047, 'C-048': c048, 'C-049': c049, 'C-051': (ctx) => c051(ctx), 'C-052': c052 };
export { c051 };
void run;

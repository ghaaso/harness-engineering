// C-053 Rest and a steady read (R-058, R-044 (b), R-043; owner: r58-1010, 2026-12-08).
// The suite was blind to the processor use of the program at rest: the build of 7 December idled at 52.4 % of one core with
// no byte appended and re-read the whole store about every 30 s (docs/program/session-tool-language-2026-12-07/DECISION.md;
// research-tree/build/TOOL-REPAIR-STATE.md, "How done is measured"). This check starts the program on a copy of the main
// fixture (any user's store, made by make-fixture.mjs; no path of one machine here), waits for its first full read, then
//   rest:   process CPU time over 30 s, the sizes of every transcript and hook log summed before and after (0 bytes appended);
//   steady: one line appended to the newest transcript; the bytes the process reads until the read that takes it in has
//           sent its data, against what was appended.
// The pass or fail is decided by the pure functions below (tested in rest-read.test.mjs); the floors and where they come from:
// - REST_SHARE, 3 % of one core: DECISION.md's line for the server, "the idle CPU stays above a few % after polling is
//   replaced by change reports ... then something other than the design is the cause"; "a few %" is set at the smallest
//   steady consumer the telemetry of 7 December found (the 1 s folder walk, 3 % of a core; the 2 ms poll 17.1 % and 16.7 %):
//   a program at or above it at rest still runs a steady loop of that order.
// - The steady read: "a steady read the size of what was added" (TOOL-REPAIR-STATE.md). What a read may read beyond the
//   line: U1's two checks before the added bytes of a file appended to (reader/src/cache.rs: the first 4,096 bytes and the
//   64 before the last whole line), and the files of the store that are not session files or hook logs (helpers' meta
//   files, the app's records, settings, the record book's index), which are small and rewritten in place, so a read may
//   open them whole. A read of any whole transcript again goes over it.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import crypto from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { cannot, sleep } from './lib.mjs';
import { target, stopTarget, feed, until } from './drive.mjs';
import { fixtureOf } from './data.mjs';

export const REST_MS = 30e3;          // the window of DECISION.md's method: process CPU time, two samples 30 s apart
export const REST_SHARE = 0.03;       // under 3 % of one core (above)
export const CHECK_BYTES = 4096 + 64; // U1's checks before the added bytes of a file appended to
export const SETTLE_MS = 10e3;        // after the first full read: the cache it writes and the page's first draw end first
export const FIRST_MS = 300e3;        // the first full read must end within this
export const TAKEN_MS = 60e3;         // the appended line must be taken in within this (the 7 December build: a read at most every 30 s)

const pct = (x) => Math.round(x * 1000) / 10 + ' %';
const num = (n) => Number(n).toLocaleString('en-GB');

// ---- the decision (pure)
// rest: { cpuMs, wallMs, appended }: the process's CPU time in the window, the window's length, bytes appended in it
export function judgeRest(r) {
  if (!r || ![r.cpuMs, r.wallMs, r.appended].every(Number.isFinite) || r.wallMs <= 0) return { pass: false, text: 'at rest: not measured' };
  if (r.appended !== 0) return { pass: false, text: 'at rest: not judged, ' + num(r.appended) + ' bytes were appended to transcripts and hook logs in the window' };
  if (r.wallMs < REST_MS) return { pass: false, text: 'at rest: the window was ' + Math.round(r.wallMs) + ' ms, shorter than ' + REST_MS + ' ms' };
  const share = r.cpuMs / r.wallMs;
  return { pass: share < REST_SHARE, share, text: 'at rest ' + pct(share) + ' of one core (' + num(Math.round(r.cpuMs)) + ' ms CPU in ' + Math.round(r.wallMs / 100) / 10 + ' s, 0 bytes appended; floor under ' + pct(REST_SHARE) + ')' };
}
// steady: { appended, files, side, readBytes, takenMs }: the bytes appended, the files appended to, the side files' bytes,
// the bytes the process read from the append until the read's data was sent, and how long that took (null: never)
export function judgeSteady(s) {
  if (!s || s.takenMs === null || s.takenMs === undefined) return { pass: false, text: 'steady read: the appended line was not taken in within ' + TAKEN_MS / 1000 + ' s' };
  if (![s.appended, s.files, s.side, s.readBytes, s.takenMs].every(Number.isFinite) || s.appended <= 0) return { pass: false, text: 'steady read: not measured (bytes read not known)' };
  const allowed = s.appended + s.files * CHECK_BYTES + s.side;
  return { pass: s.readBytes <= allowed, allowed, text: 'steady read ' + num(s.readBytes) + ' bytes for a ' + num(s.appended) + '-byte line, taken in after ' + Math.round(s.takenMs / 100) / 10 + ' s (floor ' + num(allowed) + ': the line, ' + num(s.files * CHECK_BYTES) + ' of checks, ' + num(s.side) + ' of side files)' };
}
export function judgeRestRead({ rest, steady }) {
  const a = judgeRest(rest), b = judgeSteady(steady);
  return { pass: a.pass && b.pass, value: a.text + '; ' + b.text, rest: a, steady: b };
}

// ---- what is measured
// The process's CPU time (ms) and the bytes it has read, from the system's own counters; null when the process is gone.
// Windows: Win32_Process (KernelModeTime and UserModeTime in 100 ns, ReadTransferCount); Linux: /proc (utime and stime in
// clock ticks, rchar). Elsewhere the check does not run.
export function sampleProc(pid) {
  if (process.platform === 'win32') {
    const ps = '$p = Get-CimInstance Win32_Process -Filter "ProcessId=' + Number(pid) + '"; if ($p) { "{0} {1} {2}" -f $p.KernelModeTime, $p.UserModeTime, $p.ReadTransferCount }';
    const r = spawnSync('powershell', ['-NoProfile', '-Command', ps], { encoding: 'utf8', timeout: 60e3, windowsHide: true });
    const m = /^(\d+) (\d+) (\d+)/.exec(String(r.stdout || '').trim()); if (!m) return null;
    return { cpuMs: (Number(m[1]) + Number(m[2])) / 1e4, readBytes: Number(m[3]) };
  }
  if (process.platform === 'linux') {
    let st, io; try { st = fs.readFileSync('/proc/' + pid + '/stat', 'utf8'); io = fs.readFileSync('/proc/' + pid + '/io', 'utf8'); } catch { return null; }
    const f = st.slice(st.lastIndexOf(')') + 2).split(' '), hz = Number(String(spawnSync('getconf', ['CLK_TCK'], { encoding: 'utf8' }).stdout).trim()) || 100;
    const rchar = /^rchar:\s*(\d+)/m.exec(io); if (!rchar) return null;
    return { cpuMs: ((Number(f[11]) + Number(f[12])) * 1000) / hz, readBytes: Number(rchar[1]) };
  }
  return cannot('the CPU time and bytes read of a process are read on Windows and Linux only, not on ' + process.platform);
}
// A sample with the time taken at its middle (the counters are read somewhere inside the call).
function sampleAt(pid) { const t0 = Date.now(), s = sampleProc(pid), t1 = Date.now(); if (!s) cannot('the program (process ' + pid + ') was gone'); return { ...s, at: (t0 + t1) / 2 }; }
function walk(dir, each) { let es = []; try { es = fs.readdirSync(dir, { withFileTypes: true }); } catch { return; } for (const e of es) { const f = path.join(dir, e.name); if (e.isDirectory()) walk(f, each); else if (e.isFile()) each(f); } }
const size = (f) => { try { return fs.statSync(f).size; } catch { return 0; } };
// the bytes of every transcript (session and helper) and every hook log of a fixture copy
export function logBytes(fx) { let n = 0; const add = (f) => { if (f.endsWith('.jsonl')) n += size(f); }; walk(path.join(fx, 'home', '.claude', 'projects'), add); walk(path.join(fx, 'repo', '.claude', 'logs'), add); return n; }
// the bytes of every other file the program is given (its home and its repository), before it starts
export function sideBytes(fx) { let n = 0; const add = (f) => { if (!f.endsWith('.jsonl')) n += size(f); }; walk(path.join(fx, 'home'), add); walk(path.join(fx, 'repo'), add); return n; }
// one line as Claude Code writes it: the last whole line of the newest session transcript, with a new id and a time after
// the fixture's "now"; { file, text }
export function lineToAppend(fx, at) {
  const proj = path.join(fx, 'home', '.claude', 'projects'), all = [];
  for (const fo of fs.readdirSync(proj)) { const d = path.join(proj, fo); if (!fs.statSync(d).isDirectory()) continue; for (const f of fs.readdirSync(d)) if (f.endsWith('.jsonl')) all.push({ f: path.join(d, f), m: fs.statSync(path.join(d, f)).mtimeMs }); }
  all.sort((a, b) => b.m - a.m);
  for (const x of all) {
    const ls = fs.readFileSync(x.f, 'utf8').split('\n'); ls.pop();   // the part after the last newline is not a whole line
    for (let i = ls.length - 1; i >= 0 && i >= ls.length - 50; i--) {
      let o; try { o = JSON.parse(ls[i]); } catch { continue; }
      if (!o || typeof o !== 'object' || typeof o.uuid !== 'string') continue;
      return { file: x.f, text: JSON.stringify({ ...o, parentUuid: o.uuid, uuid: crypto.randomUUID(), timestamp: new Date(at).toISOString() }) + '\n' };
    }
  }
  return cannot('the fixture has no session transcript with a line to copy');
}
async function dataJson(origin) { try { const r = await fetch(origin + '/data.json', { signal: AbortSignal.timeout(30e3) }); return r.ok ? await r.json() : null; } catch { return null; } }

// ---- the check
export async function check(ctx) {
  const fx = fixtureOf(ctx), dir = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-fxcopy-'));
  fs.cpSync(fx.dir, dir, { recursive: true });
  const side = sideBytes(dir);
  let f = null;
  try {
    const s = await target(ctx, dir);
    f = await feed(s.origin); let appendAt = null, takenAt = null;
    f.on((ev, data, at) => { if (ev === 'data' && appendAt !== null && takenAt === null && at >= appendAt) takenAt = at; });
    // the first full read: the data answers and its scope (where the program gives one) says every session file is read
    const t0 = Date.now(); let said = t0;
    const first = await until(async () => {
      if (Date.now() - said >= 60e3) { said = Date.now(); console.log('  ... C-053 waiting for the first full read, ' + Math.round((said - t0) / 1000) + ' s'); }
      const j = await dataJson(s.origin); return !!j && (!j.scope || j.scope.whole === true);
    }, FIRST_MS, 1000);
    if (first === null) cannot('the first full read had not ended after ' + FIRST_MS / 1000 + ' s');
    await sleep(SETTLE_MS);
    const b0 = logBytes(dir), a = sampleAt(s.pid); await sleep(REST_MS); const b = sampleAt(s.pid), b1 = logBytes(dir);
    const rest = { cpuMs: b.cpuMs - a.cpuMs, wallMs: b.at - a.at, appended: b1 - b0 };
    console.log('  ... C-053 ' + judgeRest(rest).text);
    const line = lineToAppend(dir, s.now + (Date.now() - s.t0)), c0 = sampleAt(s.pid);
    appendAt = Date.now(); fs.appendFileSync(line.file, line.text);
    await until(async () => takenAt !== null, TAKEN_MS, 100); if (takenAt !== null) await sleep(2000);
    const c1 = sampleAt(s.pid);
    const steady = { appended: Buffer.byteLength(line.text), files: 1, side, readBytes: c1.readBytes - c0.readBytes, takenMs: takenAt === null ? null : takenAt - appendAt };
    const j = judgeRestRead({ rest, steady });
    return { value: j.value + ' (first full read ' + Math.round((first + (t0 - s.t0)) / 100) / 10 + ' s after the start)', pass: j.pass };
  } finally {
    if (f) f.close(); await stopTarget();
    try { fs.rmSync(dir, { recursive: true, force: true }); } catch { /* still held by the stopped program: the temp folder keeps it */ }
  }
}

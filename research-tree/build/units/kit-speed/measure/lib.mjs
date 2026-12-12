// Shared reading of the thread cache written by extract.mjs. Kit speed measurements, 1 December 2026.
// Jobs as in ../time-split.mjs: a main thread is cut at each typed prompt; a job's helpers are the threads whose
// .meta.json toolUseId is an Agent call made inside it (or inside one of its helpers, depth 2).
import fs from 'node:fs'; import path from 'node:path'; import os from 'node:os';
export const CACHE = process.env.KIT_CACHE || path.join(os.tmpdir(), 'kit-speed-cache');
export const GAP = 30 * 60e3;
export function loadThreads(dir = CACHE) {
  const out = [];
  for (const f of fs.readdirSync(dir)) if (/^threads-\d+\.jsonl$/.test(f)) for (const l of fs.readFileSync(path.join(dir, f), 'utf8').split('\n')) if (l) { const o = JSON.parse(l); if (!o.error) out.push(o); }
  return out;
}
// one path form: forward slashes, lower case, drive as c:/, relative paths resolved against the thread's folder
export function norm(p, cwd) {
  if (!p) return null; let s = String(p).replace(/\\/g, '/');
  const m = /^\/([a-zA-Z])\//.exec(s); if (m) s = m[1] + ':/' + s.slice(3);
  if (!/^[a-zA-Z]:\//.test(s) && cwd) s = String(cwd).replace(/\\/g, '/').replace(/\/$/, '') + '/' + s.replace(/^\.\//, '');
  s = s.toLowerCase(); const parts = []; for (const x of s.split('/')) { if (x === '..') parts.pop(); else if (x !== '.' && x !== '') parts.push(x); }
  return parts.join('/');
}
export const q = (a, x) => { if (!a.length) return null; const b = [...a].sort((u, v) => u - v); return b[Math.min(b.length - 1, Math.floor(x * b.length))]; };
export const med = (a) => q(a, 0.5); export const p90 = (a) => q(a, 0.9);
export const r1 = (x) => (x === null || x === undefined ? null : Math.round(x * 10) / 10);
export const tok = (m) => m[3] + m[4] + m[5] + m[6];
// every timed event of a thread between t0 and t1, sorted
export function events(th, t0 = -Infinity, t1 = Infinity) {
  const e = [];
  for (const m of th.msgs) if (m[0] >= t0 && m[0] < t1) e.push(m[0]);
  for (const u of th.uses) if (u[0] >= t0 && u[0] < t1) e.push(u[0]);
  for (const r of th.res) if (r[0] >= t0 && r[0] < t1) e.push(r[0]);
  return e.sort((a, b) => a - b);
}
export function active(ev, start = null) { let a = 0; let prev = start ?? ev[0]; for (const t of ev) { const g = t - prev; if (g > 0 && g <= GAP) a += g; prev = t; } return a / 1e3; }
// the jobs of all main threads, with their helpers attached
export function buildJobs(threads) {
  const byUse = new Map(); // tool use id -> { thread, use }
  for (const th of threads) for (const u of th.uses) if (u[3] === 'helper') byUse.set(u[1], { th, u });
  const helpersOf = new Map(); // thread -> helper threads it spawned
  const resOf = (th) => new Map(th.res.map(r => [r[1], r]));
  for (const th of threads) if (th.agent && th.meta?.toolUseId) { const s = byUse.get(th.meta.toolUseId); if (s) { th.spawn = s.u; th.parent = s.th; if (!helpersOf.has(s.th)) helpersOf.set(s.th, []); helpersOf.get(s.th).push(th); } }
  const jobs = [];
  for (const th of threads) {
    if (th.agent) continue; const H = th.humans; if (!H.length) continue;
    for (let k = 0; k < H.length; k++) {
      const t0 = H[k], t1 = k + 1 < H.length ? H[k + 1] : Infinity;
      const ev = events(th, t0, t1); if (ev.length < 2) continue;
      const job = { proj: th.proj, sess: th.sess, cwd: th.cwd, t0, t1: Math.min(t1, ev[ev.length - 1] + 1), main: th, helpers: [] };
      const stack = (helpersOf.get(th) || []).filter(h => h.spawn[0] >= t0 && h.spawn[0] < t1);
      while (stack.length) { const h = stack.pop(); job.helpers.push(h); for (const g of helpersOf.get(h) || []) stack.push(g); }
      jobs.push(job);
    }
  }
  return jobs;
}
// a thread's span inside [t0, t1): its own first and last event
export function span(th, t0 = -Infinity, t1 = Infinity) { const ev = events(th, t0, t1); return ev.length ? [ev[0], ev[ev.length - 1]] : null; }
export const writes = (th, t0 = -Infinity, t1 = Infinity, cwd) => th.uses.filter(u => u[3] === 'edit' && u[0] >= t0 && u[0] < t1).map(u => norm(u[4][0], cwd || th.cwd)).filter(Boolean);
export const reads = (th, t0 = -Infinity, t1 = Infinity, cwd) => th.uses.filter(u => u[3] === 'read' && u[0] >= t0 && u[0] < t1).map(u => norm(u[4][0], cwd || th.cwd)).filter(Boolean);
export const searches = (th, t0 = -Infinity, t1 = Infinity, cwd) => th.uses.filter(u => (u[2] === 'Grep' || u[2] === 'Glob' || u[2] === 'LS') && u[0] >= t0 && u[0] < t1).map(u => norm(u[4][0] || '.', cwd || th.cwd)).filter(Boolean);
// size classes as ../time-split.mjs (geometric midpoints of 4, 40 and 240 minutes)
export const SIZE = (s) => s < 12.6 * 60 ? 'small' : s < 98 * 60 ? '40-minute' : '4-hour';
export const CLASSES = ['small', '40-minute', '4-hour'];
// active time as ../time-split.mjs counts it: a gap is credited only when it ends at a model message, a tool call or a
// tool result (a background-completion notice only moves the clock; a wait on the person is not credited)
export function activeTS(th, t0 = -Infinity, t1 = Infinity, start = null) {
  const person = new Set(th.uses.filter(u => u[3] === 'person').map(u => u[1])); const e = [];
  for (const m of th.msgs) e.push([m[0], 1]); for (const u of th.uses) e.push([u[0], 1]); for (const r of th.res) e.push([r[0], person.has(r[1]) ? 0 : 1]); for (const n of th.notifs) e.push([n[0], 0]);
  const w = e.filter(x => x[0] >= t0 && x[0] < t1).sort((a, b) => a[0] - b[0]); if (!w.length) return 0;
  let a = 0, prev = start ?? w[0][0]; for (const [t, c] of w) { const g = t - prev; if (c && g > 0 && g <= GAP) a += g; prev = t; } return a / 1e3;
}
export const jobActive = (j) => activeTS(j.main, j.t0, j.t1, j.t0);
export const threadActive = (th, t0 = -Infinity, t1 = Infinity) => activeTS(th, t0, t1);
export const frontOf = (j, fw) => activeTS(j.main, j.t0, fw ?? j.t1, j.t0);
export const firstWriteT = (th, t0 = -Infinity, t1 = Infinity) => { const u = th.uses.find(u => u[3] === 'edit' && u[0] >= t0 && u[0] < t1); return u ? u[0] : null; };
export const resMap = (th) => new Map(th.res.map(r => [r[1], r]));
export function notifMap(threads) { const m = new Map(); for (const th of threads) for (const n of th.notifs) if (!m.has(n[1])) m.set(n[1], n); return m; }
// the pass line of ../check-speed.mjs for one (W, F, p, c); START the measured fresh start (210 s)
export function lineOf(W, F, p, c, START = 210) { const pMax = Math.max(1, p); const sp = F + (W - F) / pMax + c; const P = Math.max(1, Math.min(pMax, Math.floor(W / sp))); const line = Math.max(1, W / (W / P + sp)); const tKit = P === 1 ? W : F + START + (W - F) / P + c; const gain = tKit < W ? W / tKit : 1; return { P, line: +line.toFixed(2), gain: +gain.toFixed(2), eff: +(gain / (tKit < W ? P : 1)).toFixed(2) }; }
export const stats = (a) => ({ n: a.length, med: r1(med(a)), p90: r1(p90(a)) });
export const ctxOf = (m) => m[3] + m[4] + m[5];
export function out(name, obj) { const p = path.join(path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1')), 'out'); fs.mkdirSync(p, { recursive: true }); fs.writeFileSync(path.join(p, name + '.json'), JSON.stringify(obj, null, 1)); console.log(JSON.stringify(obj.summary ?? obj, null, 1)); }

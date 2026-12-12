// Where a session's time goes: every gap between events of one transcript (at most 30 min) is given to the event
// that ends it: a tool result to that tool's kind (the tool was running), an assistant line to the model, a typed
// prompt to the person (not counted). Reads the owner's held transcripts only; no run, no network.
// Output: time-split.json and a printed summary. Kit speed round, 1 December 2026.
import fs from 'node:fs'; import path from 'node:path'; import readline from 'node:readline'; import { fileURLToPath } from 'node:url';
const ROOT = 'C:/Users/User/.claude/projects';
const OUT = path.dirname(fileURLToPath(import.meta.url));
const GAP = 30 * 60e3;
const TEST = /(\b(npm|pnpm|yarn|bun)\s+(run\s+)?test\b|\bnode\s+--test\b|\bpytest\b|python3?\s+-m\s+(pytest|unittest)|\bcargo\s+(test|nextest)\b|\bgo\s+test\b|\bjest\b|\bvitest\b|\bmocha\b|gradlew?(\.bat)?\s+\S*[tT]est|\bflutter\s+test\b|\bdotnet\s+test\b|\bmvn\s+\S*test|\bphpunit\b|\brspec\b|\.test\.(mjs|js|ts)\b|selftest)/;
const BUILD = /(\bcargo\s+(build|check|clippy)\b|\btsc\b|\bnpm\s+run\s+(build|lint|typecheck)\b|\bgo\s+(build|vet)\b|\bmvn\s+\S*(compile|package)|gradlew?(\.bat)?\s+\S*(build|assemble)|\bdotnet\s+build\b|\beslint\b|\bnode\s+--check\b)/;
const KIND = (name, input) => {
  if (name === 'Read' || name === 'NotebookRead') return 'read';
  if (name === 'Grep' || name === 'Glob' || name === 'LS' || name === 'ToolSearch') return 'search';
  if (name === 'Edit' || name === 'Write' || name === 'MultiEdit' || name === 'NotebookEdit') return 'edit';
  if (name === 'Agent' || name === 'Task') return 'helper';
  if (name === 'Bash' || name === 'PowerShell') { const c = input?.command || ''; return TEST.test(c) ? 'test' : BUILD.test(c) ? 'build' : 'shell'; }
  if (name === 'WebFetch' || name === 'WebSearch') return 'web';
  if (/AskUserQuestion|ExitPlanMode/.test(name)) return 'person';
  return 'other';
};
const KINDS = ['model', 'read', 'search', 'edit', 'shell', 'build', 'test', 'helper', 'web', 'other', 'person'];
const tsOf = (o) => (o.timestamp ? Date.parse(o.timestamp) : NaN);
const textOf = (c) => typeof c === 'string' ? c : Array.isArray(c) ? c.filter(b => b.type === 'text').map(b => b.text).join(' ') : '';
function isHuman(o) {
  if (o.type !== 'user' || o.isMeta) return false;
  const c = o.message?.content; if (Array.isArray(c) && c.some(b => b.type === 'tool_result')) return false;
  if (o.turnOrigin) return o.turnOrigin === 'human';
  if (o.origin?.kind) return o.origin.kind === 'human';
  if (o.promptSource || o.isSidechain) return false;
  const t = textOf(c).trimStart(); if (!t) return false;
  return !/^<(task-notification|local-command-stdout|system-reminder|ci-monitor-event|side-sessions-event)/.test(t);
}
async function* lines(f) { const rl = readline.createInterface({ input: fs.createReadStream(f, { encoding: 'utf8' }), crlfDelay: Infinity }); for await (const l of rl) yield l; }
// One thread: returns segments (jobs) for a main thread, or one segment for a helper.
async function scan(file, isMain) {
  const segs = []; let cur = null; let prevT = NaN; const use = new Map();
  const open = (t) => { cur = { t0: t, by: Object.fromEntries(KINDS.map(k => [k, 0])), firstWrite: null, files: new Set(), tests: 0, spawns: 0, sessions: 0, readsBeforeWrite: 0 }; segs.push(cur); };
  if (!isMain) open(NaN);
  for await (const l of lines(file)) {
    let o; try { o = JSON.parse(l); } catch { continue; }
    const t = tsOf(o); if (isNaN(t)) continue;
    if (isMain && isHuman(o)) { open(t); prevT = t; continue; }
    if (!cur) { prevT = t; continue; }
    if (isNaN(cur.t0)) cur.t0 = t;
    const g = !isNaN(prevT) && t >= prevT && t - prevT <= GAP ? (t - prevT) / 1e3 : 0;
    const c = o.message?.content;
    let kind = null;
    if (o.type === 'assistant') {
      kind = 'model';
      if (Array.isArray(c)) for (const b of c) if (b.type === 'tool_use') {
        const k = KIND(b.name, b.input); use.set(b.id, k);
        if (k === 'edit') { const p = b.input?.file_path || b.input?.notebook_path; if (p) cur.files.add(p); if (cur.firstWrite === null) cur.firstWrite = t; }
        if (k === 'test') cur.tests++;
        if (k === 'helper') cur.spawns++;
        if (/start_session$/.test(b.name)) cur.sessions++;
      }
    } else if (o.type === 'user' && Array.isArray(c)) {
      const r = c.find(b => b.type === 'tool_result'); if (r) kind = use.get(r.tool_use_id) || 'other';
    }
    if (kind) { cur.by[kind] += g; if (cur.firstWrite === null) cur.readsBeforeWrite += g; }
    prevT = t;
  }
  return segs.map(s => { const act = KINDS.reduce((a, k) => a + (k === 'person' ? 0 : s.by[k]), 0); return { act, by: s.by, files: s.files.size, tests: s.tests, spawns: s.spawns, sessions: s.sessions, front: s.firstWrite === null ? act : s.readsBeforeWrite }; });
}
function walk(dir) { const out = []; if (!fs.existsSync(dir)) return out; for (const e of fs.readdirSync(dir, { withFileTypes: true })) { const p = path.join(dir, e.name); if (e.isDirectory()) out.push(...walk(p)); else if (e.name.endsWith('.jsonl')) out.push(p); } return out; }
const main = [], helpers = [];
for (const d of fs.readdirSync(ROOT)) {
  const p = path.join(ROOT, d); if (!fs.statSync(p).isDirectory()) continue;
  for (const f of fs.readdirSync(p)) {
    if (!f.endsWith('.jsonl')) continue; const sess = f.slice(0, -6);
    for (const s of await scan(path.join(p, f), true)) if (s.act > 0) main.push({ proj: d, ...s });
    for (const hf of walk(path.join(p, sess, 'subagents'))) for (const s of await scan(hf, false)) if (s.act > 0) helpers.push({ proj: d, ...s });
  }
}
const q = (a, x) => { if (!a.length) return null; const b = [...a].sort((u, v) => u - v); return b[Math.min(b.length - 1, Math.floor(x * b.length))]; };
const share = (rows) => { const tot = rows.reduce((a, r) => a + r.act, 0) || 1; return Object.fromEntries(KINDS.filter(k => k !== 'person').map(k => [k, +(rows.reduce((a, r) => a + r.by[k], 0) / tot).toFixed(3)])); };
// size classes: geometric midpoints between the brief's sizes (about 4 min, 40 min, 240 min): 12.6 min and 98 min
const SIZE = (s) => s < 12.6 * 60 ? 'small' : s < 98 * 60 ? '40-minute' : '4-hour';
const writing = main.filter(r => r.files > 0);
const summary = { n: { mainJobs: main.length, writingJobs: writing.length, helperThreads: helpers.length } };
for (const cls of ['small', '40-minute', '4-hour']) {
  const rows = writing.filter(r => SIZE(r.act) === cls); const solo = rows.filter(r => r.spawns === 0 && r.sessions === 0);
  summary[cls] = {
    jobs: rows.length, soloJobs: solo.length, withTests: rows.filter(r => r.tests > 0).length,
    medianActive: q(rows.map(r => r.act), 0.5), medianFront: q(rows.map(r => r.front), 0.5), medianFiles: q(rows.map(r => r.files), 0.5),
    medianTestSeconds: q(rows.filter(r => r.tests > 0).map(r => r.by.test), 0.5),
    shareAll: share(rows), shareSolo: share(solo),
  };
}
summary.helpers = { threads: helpers.length, medianActive: q(helpers.map(r => r.act), 0.5), medianFront: q(helpers.map(r => r.front), 0.5), share: share(helpers) };
fs.writeFileSync(path.join(OUT, 'time-split.json'), JSON.stringify({ summary, main: main.map(r => ({ proj: r.proj, act: Math.round(r.act), front: Math.round(r.front), files: r.files, tests: r.tests, spawns: r.spawns, sessions: r.sessions, by: Object.fromEntries(Object.entries(r.by).map(([k, v]) => [k, Math.round(v)])) })) }));
console.log(JSON.stringify(summary, null, 1));

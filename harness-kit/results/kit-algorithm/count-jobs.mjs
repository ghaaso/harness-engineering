// Counts, from the owner's Claude Code transcripts on this PC, what each of his jobs did.
// A job = one prompt he typed (turnOrigin human, or an old-format plain prompt) and everything the session
// and its helpers did until his next typed prompt. No model, no network. Writes jobs.jsonl and constants.json
// next to this file. Run: node --max-old-space-size=8192 count-jobs.mjs
import fs from 'fs'; import path from 'path'; import readline from 'readline'; import { fileURLToPath } from 'url';
const ROOT = 'C:/Users/User/.claude/projects';
const OUT = path.dirname(fileURLToPath(import.meta.url));
const GAP = 30 * 60e3; // a silence longer than 30 min (no event in the session or any helper) is not counted as work
const WRITE_TOOLS = new Set(['Edit', 'Write', 'MultiEdit', 'NotebookEdit']);
const SPAWN_TOOLS = new Set(['Agent', 'Task']);
const CODE = /\.(js|mjs|cjs|ts|tsx|jsx|py|rs|go|java|kt|kts|swift|dart|c|h|cc|cpp|hpp|cs|rb|php|sql|sh|ps1|vue|svelte|css|scss|gradle)$/i;
const TEST = /(\b(npm|pnpm|yarn|bun)\s+(run\s+)?test\b|\bnode\s+--test\b|\bpytest\b|python3?\s+-m\s+(pytest|unittest)|\bcargo\s+(test|nextest)\b|\bgo\s+test\b|\bjest\b|\bvitest\b|\bmocha\b|gradlew?(\.bat)?\s+\S*[tT]est|\bflutter\s+test\b|\bdotnet\s+test\b|\bmvn\s+\S*test|\bphpunit\b|\brspec\b|\.test\.(mjs|js|ts)\b|selftest)/;
const tsOf = (o) => (o.timestamp ? Date.parse(o.timestamp) : NaN);
async function* lines(f) { const rl = readline.createInterface({ input: fs.createReadStream(f, { encoding: 'utf8' }), crlfDelay: Infinity }); for await (const l of rl) yield l; }
function textOf(c) { return typeof c === 'string' ? c : Array.isArray(c) ? c.filter(b => b.type === 'text').map(b => b.text).join(' ') : ''; }
function isHuman(o) {
  if (o.type !== 'user' || o.isMeta) return false;
  const c = o.message?.content; if (Array.isArray(c) && c.some(b => b.type === 'tool_result')) return false;
  if (o.turnOrigin) return o.turnOrigin === 'human';
  if (o.origin?.kind) return o.origin.kind === 'human';
  if (o.promptSource || o.isSidechain) return false;
  const t = textOf(c).trimStart(); if (!t) return false;
  return !/^<(task-notification|local-command-stdout|system-reminder|ci-monitor-event|side-sessions-event)/.test(t);
}
const jobs = new Map(); const toolJob = new Map(); const toolStart = new Map(); const spawnAt = new Map();
const testDur = new Map(); const helperStart = [];
async function scanThread(file, jobIdFixed, sess, proj, isMain, helperMeta) {
  let cur = jobIdFixed; let firstAsst = null;
  for await (const l of lines(file)) {
    if (l.startsWith('{"type":"api-request') || (!l.includes('"type":"user"') && !l.includes('"type":"assistant"'))) continue;
    let o; try { o = JSON.parse(l); } catch { continue; }
    if (o.type !== 'user' && o.type !== 'assistant') continue;
    const t = tsOf(o);
    if (isMain && isHuman(o)) {
      cur = `${sess}:${o.promptId || o.uuid}`;
      jobs.set(cur, { id: cur, proj, sess, t0: t, prompt: textOf(o.message?.content).slice(0, 160).replace(/\s+/g, ' '), ev: { main: [] }, files: new Set(), firstWrite: null, tests: 0, spawns: 0, sessionsStarted: 0, tokens: 0, msgIds: new Set(), threads: 1 });
    }
    if (!cur || !jobs.has(cur)) continue;
    const J = jobs.get(cur); const key = isMain ? 'main' : helperMeta.id; (J.ev[key] ||= []).push(t);
    if (o.type === 'assistant') {
      if (firstAsst === null && !isNaN(t)) firstAsst = t;
      const u = o.message?.usage; const mid = o.message?.id;
      if (u && mid && !J.msgIds.has(mid)) { J.msgIds.add(mid); J.tokens += (u.input_tokens || 0) + (u.cache_creation_input_tokens || 0) + (u.cache_read_input_tokens || 0) + (u.output_tokens || 0); }
      for (const b of o.message?.content || []) {
        if (b.type !== 'tool_use') continue; toolJob.set(b.id, cur); toolStart.set(b.id, { t, name: b.name, cmd: b.input?.command, bg: !!b.input?.run_in_background, proj });
        if (WRITE_TOOLS.has(b.name)) { const fp = b.input?.file_path || b.input?.notebook_path; if (fp) { J.files.add(fp.replace(/\\/g, '/').toLowerCase()); if (J.firstWrite === null || t < J.firstWrite) J.firstWrite = t; } }
        if (SPAWN_TOOLS.has(b.name)) { J.spawns++; spawnAt.set(b.id, t); }
        if (/start_session$/.test(b.name)) J.sessionsStarted++;
        if ((b.name === 'Bash' || b.name === 'PowerShell') && TEST.test(b.input?.command || '')) J.tests++;
      }
    } else if (o.type === 'user' && Array.isArray(o.message?.content)) {
      for (const b of o.message.content) {
        if (b.type !== 'tool_result') continue; const s = toolStart.get(b.tool_use_id);
        if (s && !s.bg && (s.name === 'Bash' || s.name === 'PowerShell') && TEST.test(s.cmd || '') && t > s.t) { if (!testDur.has(s.proj)) testDur.set(s.proj, []); testDur.get(s.proj).push((t - s.t) / 1e3); }
      }
    }
  }
  if (!isMain && helperMeta?.toolUseId && spawnAt.has(helperMeta.toolUseId) && firstAsst) helperStart.push((firstAsst - spawnAt.get(helperMeta.toolUseId)) / 1e3);
}
function walk(dir) { const out = []; if (!fs.existsSync(dir)) return out; for (const e of fs.readdirSync(dir, { withFileTypes: true })) { const p = path.join(dir, e.name); if (e.isDirectory()) out.push(...walk(p)); else if (e.name.endsWith('.jsonl')) out.push(p); } return out; }
async function firstTime(f) { for await (const l of lines(f)) { try { const o = JSON.parse(l); if (o.timestamp) return Date.parse(o.timestamp); } catch {} } return NaN; }
for (const d of fs.readdirSync(ROOT)) {
  const p = path.join(ROOT, d); if (!fs.statSync(p).isDirectory()) continue;
  const proj = d.replace(/--claude-worktrees-.*$/, '');
  for (const f of fs.readdirSync(p)) {
    if (!f.endsWith('.jsonl')) continue; const sess = f.slice(0, -6);
    await scanThread(path.join(p, f), null, sess, proj, true);
    const helpers = [];
    for (const hf of walk(path.join(p, sess, 'subagents'))) { let meta = {}; try { meta = JSON.parse(fs.readFileSync(hf.replace(/\.jsonl$/, '.meta.json'), 'utf8')); } catch {} helpers.push({ hf, meta, first: await firstTime(hf) }); }
    helpers.sort((a, b) => a.first - b.first);
    let pending = helpers;
    for (let pass = 0; pass < 6 && pending.length; pass++) {
      const next = [];
      for (const h of pending) { const jid = toolJob.get(h.meta.toolUseId); if (!jid) { next.push(h); continue; } jobs.get(jid).threads++; await scanThread(h.hf, jid, sess, proj, false, { id: path.basename(h.hf), toolUseId: h.meta.toolUseId }); }
      if (next.length === pending.length) break; pending = next;
    }
    for (const h of pending) { // not linked by tool id: the job of this session that was running when it started
      const cands = [...jobs.values()].filter(J => J.sess === sess && J.t0 <= h.first).sort((a, b) => b.t0 - a.t0);
      if (cands[0]) { cands[0].threads++; await scanThread(h.hf, cands[0].id, sess, proj, false, { id: path.basename(h.hf) }); }
    }
  }
}
function active(ts) { const a = ts.filter(x => !isNaN(x)).sort((x, y) => x - y); let s = 0; for (let i = 1; i < a.length; i++) { const g = a[i] - a[i - 1]; if (g <= GAP) s += g; } return s / 1e3; }
function maxConc(ev) {
  const iv = Object.entries(ev).filter(([k]) => k !== 'main').map(([, ts]) => { const a = ts.filter(x => !isNaN(x)); return [Math.min(...a), Math.max(...a)]; }).filter(([a, b]) => isFinite(a) && isFinite(b));
  const pts = iv.flatMap(([a, b]) => [[a, 1], [b, -1]]).sort((x, y) => x[0] - y[0] || x[1] - y[1]); let c = 0, m = 0; for (const [, d] of pts) { c += d; m = Math.max(m, c); } return m;
}
const med = (a) => { const s = [...a].sort((x, y) => x - y); return s.length ? s[Math.floor(s.length / 2)] : null; };
const q = (a, p) => { const s = [...a].sort((x, y) => x - y); return s.length ? s[Math.floor(p * (s.length - 1))] : null; };
const out = [];
for (const J of jobs.values()) {
  const all = Object.values(J.ev);
  const wall = active(all.flat()); // wall-clock time the job was active (session or any helper)
  const work = all.reduce((s, ts) => s + active(ts), 0); // serial-equivalent work: the sum over threads
  const fw = J.firstWrite;
  const front = fw ? active([J.t0, ...all.flat().filter(x => x <= fw)]) : wall; // before the first file write
  const workAfter = fw ? all.reduce((s, ts) => s + active([fw, ...ts.filter(x => x >= fw)]), 0) : 0;
  const files = [...J.files]; const code = files.filter(f => CODE.test(f));
  out.push(JSON.stringify({ id: J.id, proj: J.proj, t0: isNaN(J.t0) ? null : new Date(J.t0).toISOString(), prompt: J.prompt, wall: Math.round(wall), work: Math.round(work), front: Math.round(front), workAfter: Math.round(workAfter), files: files.length, codeFiles: code.length, tests: J.tests, spawns: J.spawns, sessionsStarted: J.sessionsStarted, threads: J.threads, maxConcHelpers: maxConc(J.ev), tokens: J.tokens }));
}
fs.writeFileSync(path.join(OUT, 'jobs.jsonl'), out.join('\n') + '\n');
const S = Object.fromEntries([...testDur].map(([k, v]) => [k, { n: v.length, median: med(v), p75: q(v, 0.75) }]));
const allTests = [...testDur.values()].flat();
fs.writeFileSync(path.join(OUT, 'constants.json'), JSON.stringify({ helperStartSeconds: { n: helperStart.length, p25: q(helperStart, 0.25), median: med(helperStart), p75: q(helperStart, 0.75) }, testSecondsAll: { n: allTests.length, p25: q(allTests, 0.25), median: med(allTests), p75: q(allTests, 0.75) }, testSecondsByProject: S }, null, 1));
console.log('jobs', jobs.size, 'helpers timed', helperStart.length);

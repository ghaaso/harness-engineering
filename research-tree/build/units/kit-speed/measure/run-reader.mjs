// The fork-start run (D61), read from the six sessions' own transcripts. Per start: seconds from its prompt to its first
// model message, first call, first file write and last message; tokens (input + cache creation + cache read + output,
// once per message id, the largest figure per field) to the first write and in all; calls to the first write and in all;
// the cache-read share; the first message's cache creation and cache read (whether the start read a cached prefix).
// A fork's file begins with a copy of the lead's lines: only lines whose sessionId is the file's own id are counted.
// A write: Write, Edit, MultiEdit, NotebookEdit, or a shell command that redirects into a file or calls writeFileSync.
// Run: node run-reader.mjs A-fresh=<session id> A-fork=<session id> ...   Kit speed measurements, 1 December 2026.
import fs from 'node:fs'; import path from 'node:path'; import { fileURLToPath } from 'node:url';
const DIR = 'C:/Users/User/.claude/projects/C--Users-User-Documents-projects-harness-engineering';
const HERE = path.dirname(fileURLToPath(import.meta.url));
const SHW = /(^|[^0-9&<>])>>?\s*(?!\/dev\/null|&|\$null)["']?[\w./:\\~-]|\btee\b|write(File)?Sync|appendFileSync|Set-Content|Out-File|Add-Content/;
const isWrite = (b) => ['Write', 'Edit', 'MultiEdit', 'NotebookEdit'].includes(b.name) || (['Bash', 'PowerShell'].includes(b.name) && SHW.test(String(b.input?.command || '')));
const ts = (o) => Date.parse(o.timestamp);
const OUT = { A: /retriever-cards/, B: /count1.(mjs|json|md)|COUNT1/, C: /C-method/ }; // the part's own output file
// a first write of the output: a write whose input names the part's output file (a scratch file written first is not it)
const rows = [];
for (const arg of process.argv.slice(2)) {
  const [label, id] = arg.split('='); const file = path.join(DIR, id + '.jsonl');
  const L = fs.readFileSync(file, 'utf8').split('\n').filter(Boolean).map((l) => { try { return JSON.parse(l); } catch { return null; } }).filter((o) => o && o.sessionId === id);
  const start = L.find((o) => o.type === 'user' && JSON.stringify(o.message || '').includes('fork-start run'));
  const t0 = ts(start); const own = L.filter((o) => ts(o) >= t0);
  const msgs = new Map(); const uses = []; const seen = new Set();
  for (const o of own) {
    if (o.type !== 'assistant' || !o.message) continue; const m = o.message; const u = m.usage || {};
    const k = m.id || o.uuid; const p = msgs.get(k) || { t: ts(o), model: m.model, in: 0, cc: 0, cr: 0, out: 0 };
    p.in = Math.max(p.in, u.input_tokens || 0); p.cc = Math.max(p.cc, u.cache_creation_input_tokens || 0); p.cr = Math.max(p.cr, u.cache_read_input_tokens || 0); p.out = Math.max(p.out, u.output_tokens || 0); msgs.set(k, p);
    for (const b of m.content || []) if (b.type === 'tool_use' && !seen.has(b.id)) { seen.add(b.id); uses.push({ t: ts(o), name: b.name, w: isWrite(b), o: isWrite(b) && OUT[label[0]].test(JSON.stringify(b.input || {})), mid: k }); }
  }
  const M = [...msgs.values()].sort((a, b) => a.t - b.t); const tok = (m) => m.in + m.cc + m.cr + m.out;
  const fw = uses.find((u) => u.w); const fwT = fw ? fw.t : null; const fo = uses.find((u) => u.o);
  const toFw = fw ? M.filter((m) => m.t <= fwT) : [];
  const sum = (ms, f) => ms.reduce((a, m) => a + f(m), 0); const s = (t) => t === null ? null : Math.round((t - t0) / 1e3);
  rows.push({ label, id: id.slice(0, 8), model: [...new Set(M.map((m) => m.model))].join(','), messages: M.length,
    firstMsgS: s(M[0]?.t ?? null), firstCallS: s(uses[0]?.t ?? null), firstWriteS: s(fwT), firstWriteBy: fw?.name ?? null, firstOutputWriteS: s(fo?.t ?? null), callsToOutput: fo ? uses.filter((u) => u.t < fo.t).length : null, tokToOutputM: fo ? +(sum(M.filter((m) => m.t <= fo.t), tok) / 1e6).toFixed(3) : null, lastMsgS: s(M.at(-1)?.t ?? null),
    callsToFw: fw ? uses.filter((u) => u.t < fwT).length : null, calls: uses.length,
    tokToFwM: fw ? +(sum(toFw, tok) / 1e6).toFixed(3) : null, tokM: +(sum(M, tok) / 1e6).toFixed(3),
    crShare: +(sum(M, (m) => m.cr) / Math.max(1, sum(M, tok))).toFixed(3), crShareToFw: fw ? +(sum(toFw, (m) => m.cr) / Math.max(1, sum(toFw, tok))).toFixed(3) : null,
    first: M[0] ? { in: M[0].in, cc: M[0].cc, cr: M[0].cr } : null, outTokens: sum(M, (m) => m.out) });
}
fs.mkdirSync(path.join(HERE, 'out'), { recursive: true });
fs.writeFileSync(path.join(HERE, 'out', 'fork-run.json'), JSON.stringify(rows, null, 1));
for (const r of rows) console.log(JSON.stringify(r));

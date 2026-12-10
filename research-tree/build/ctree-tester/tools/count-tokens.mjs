// Count tokens in Claude Code transcripts, once per message id (four counts).
// usage: node count-tokens.mjs <file-or-dir> ...   (a dir: every *.jsonl under it, recursively)
import fs from 'node:fs'; import path from 'node:path';
const files = [];
function walk(p) { const st = fs.statSync(p); if (st.isDirectory()) { for (const e of fs.readdirSync(p)) walk(path.join(p, e)); } else if (p.endsWith('.jsonl')) files.push(p); }
for (const a of process.argv.slice(2)) if (fs.existsSync(a)) walk(a);
const seen = new Map(); const per = {};
for (const f of files) {
  const label = path.basename(f); per[label] ??= { input: 0, cc: 0, cr: 0, out: 0, msgs: 0, model: {} };
  for (const line of fs.readFileSync(f, 'utf8').split('\n')) {
    if (!line.includes('"usage"')) continue; let j; try { j = JSON.parse(line); } catch { continue; }
    const m = j.message; if (!m || !m.usage || !m.id) continue;
    const key = m.id; const u = m.usage;
    const rec = { input: u.input_tokens || 0, cc: u.cache_creation_input_tokens || 0, cr: u.cache_read_input_tokens || 0, out: u.output_tokens || 0, model: m.model, label };
    const prev = seen.get(key);
    // streaming writes several lines per id; keep the one with the largest output count
    if (!prev || rec.out >= prev.out) seen.set(key, rec);
  }
}
const tot = { input: 0, cc: 0, cr: 0, out: 0, n: 0 }; const byModel = {};
for (const r of seen.values()) {
  const p = per[r.label]; p.input += r.input; p.cc += r.cc; p.cr += r.cr; p.out += r.out; p.msgs++;
  for (const k of ['input', 'cc', 'cr', 'out']) tot[k] += r[k]; tot.n++;
  byModel[r.model] ??= 0; byModel[r.model] += r.input + r.cc + r.cr + r.out;
}
const M = x => (x / 1e6).toFixed(2);
for (const [k, p] of Object.entries(per)) if (p.msgs) console.log(`${k}\t${p.msgs} msgs\t${M(p.input + p.cc + p.cr + p.out)} M (in ${M(p.input)}, cc ${M(p.cc)}, cr ${M(p.cr)}, out ${M(p.out)})`);
console.log(`TOTAL\t${tot.n} msgs\t${M(tot.input + tot.cc + tot.cr + tot.out)} M (in ${M(tot.input)}, cc ${M(tot.cc)}, cr ${M(tot.cr)}, out ${M(tot.out)})`);
console.log('by model', Object.fromEntries(Object.entries(byModel).map(([k, v]) => [k, M(v)])));

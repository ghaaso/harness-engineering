import fs from 'node:fs'; import path from 'node:path';
const base = 'C:/Users/User/.claude/projects/C--Users-User-Documents-projects-harness-engineering';
const rows = [];
for (const s of process.argv.slice(2)) {
  const dir = path.join(base, s, 'subagents');
  for (const f of fs.readdirSync(dir).filter(f => f.endsWith('.jsonl'))) {
    const lines = fs.readFileSync(path.join(dir, f), 'utf8').split('\n').filter(Boolean);
    let t0 = null, t1 = null, seen = new Set(), tok = 0, fresh = 0, calls = 0, first = '';
    for (const l of lines) { let j; try { j = JSON.parse(l); } catch { continue; }
      if (j.timestamp) { const t = Date.parse(j.timestamp); if (!t0 || t < t0) t0 = t; if (!t1 || t > t1) t1 = t; }
      if (!first && j.type === 'user') { const c = j.message?.content; first = (typeof c === 'string' ? c : (c?.find?.(x => x.type === 'text')?.text || '')).replace(/\s+/g, ' ').slice(0, 70); }
      const u = j.message?.usage, id = j.message?.id;
      if (j.type === 'assistant' && u && id && !seen.has(id)) { seen.add(id); calls++;
        const a = (u.input_tokens||0)+(u.cache_creation_input_tokens||0)+(u.output_tokens||0); fresh += a; tok += a + (u.cache_read_input_tokens||0); } }
    rows.push({ s: s.slice(0, 8), min: Math.round((t1 - t0) / 60000), M: +(tok / 1e6).toFixed(2), fresh: +(fresh / 1e6).toFixed(2), calls, first });
  }
}
rows.sort((a, b) => b.min - a.min);
for (const r of rows) console.log(`${r.s} ${String(r.min).padStart(4)} min ${String(r.M).padStart(6)} M ${String(r.fresh).padStart(5)} fresh ${String(r.calls).padStart(4)} calls | ${r.first}`);
const big = rows.filter(r => r.M >= 2); const rate = big.reduce((a, r) => a + r.min, 0) / big.reduce((a, r) => a + r.M, 0);
console.log(`helpers ${rows.length}; of 2 M or more: ${big.length}, minutes per M tokens ${rate.toFixed(1)}`);

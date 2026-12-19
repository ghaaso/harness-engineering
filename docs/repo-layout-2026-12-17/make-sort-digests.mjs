// The sort of 2026-12-19, step 2: one digest per area for a reader. Read-only on the repository.
// node make-sort-digests.mjs <sort folder>     reads <sort folder>/to-read.tsv (from make-sort-batches.mjs)
// A set is one file, or the files of one folder that have the same shape (same type, same name once numbers are
// taken out, and for JSON the same top-level keys). A reader gives one row per set; sets.tsv maps a set to its files.
import { readFileSync, writeFileSync, openSync, readSync, closeSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
const dir = process.argv[2];
const rows = readFileSync(`${dir}/to-read.tsv`, 'utf8').split('\n').slice(1).filter(Boolean).map((l) => { const [p, cls, s] = l.split('\t'); return { p, cls, s: +s }; });
const tracked = execFileSync('git', ['-c', 'core.longpaths=true', 'ls-files'], { encoding: 'utf8', maxBuffer: 1 << 30 }).split('\n').filter(Boolean);
const listed = new Set(rows.map((r) => r.p));
const seg = (p, i) => p.split('/')[i];
const batchOf = (p) => {
  if (p.startsWith('research-tree/build/')) { const a = seg(p, 2);
    if (a === 'replays') return 'A'; if (a === 'units') return 'B'; if (a === 'improve') return 'C';
    if (a === 'model2' || a === 'model-build') return 'E';
    if (['facts', 'landings', 'suites', 'check', 'reports'].includes(a)) return 'F';
    if (a === 'tool-screens' || a === 'tool-repair') return 'G';
    return 'H'; }
  if (p.startsWith('docs/program/')) { const a = seg(p, 2); return (a === 'monitor' || a.startsWith('session-tool-')) ? 'G' : 'D'; }
  if (p.startsWith('harness-kit-final/')) return 'D';
  return 'H';
};
const DOC = new Set(['md', 'html', 'htm', 'pdf', 'drawio', 'svg', 'docx', 'pptx']);
const ext = (p) => (/\.([A-Za-z0-9]+)$/.exec(p) || [, ''])[1].toLowerCase();
const norm = (n) => n.replace(/[0-9a-f]{7,}/gi, '#').replace(/\d+/g, '#');
const head = (p, n) => { const b = Buffer.alloc(Math.min(4096, Math.max(n * 3, 600))); let k = 0; try { const fd = openSync(p, 'r'); k = readSync(fd, b, 0, b.length, 0); closeSync(fd); } catch { return '(unreadable)'; }
  const s = b.subarray(0, k); if (s.subarray(0, 1000).includes(0)) return '(binary)';
  return s.toString('utf8').replace(/\s+/g, ' ').trim().slice(0, n); };
const keys = (p, s) => { if (ext(p) !== 'json' || s > 400000) return ''; try { const j = JSON.parse(readFileSync(p, 'utf8')); return Array.isArray(j) ? 'array' : Object.keys(j).sort().join(',').slice(0, 300); } catch { return 'unparsed'; } };
const dirOf = (p) => p.split('/').slice(0, -1).join('/');
const batches = {}; for (const r of rows) (batches[batchOf(r.p)] = batches[batchOf(r.p)] || []).push(r);
const setsOut = ['set\tfiles\tpath']; const summary = [];
for (const b of Object.keys(batches).sort()) {
  const byDir = {}; for (const r of batches[b]) (byDir[dirOf(r.p)] = byDir[dirOf(r.p)] || []).push(r);
  // sets
  const sets = [];
  for (const d of Object.keys(byDir).sort()) {
    const groups = {};
    for (const r of byDir[d].sort((x, y) => x.p < y.p ? -1 : 1)) { const n = r.p.split('/').pop(); const k = ext(n) + '|' + norm(n) + '|' + keys(r.p, r.s); (groups[k] = groups[k] || []).push(r); }
    for (const g of Object.values(groups)) { const isDoc = DOC.has(ext(g[0].p)); if (g.length >= (isDoc ? 4 : 2)) sets.push({ d, files: g }); else for (const r of g) sets.push({ d, files: [r] }); }
  }
  sets.sort((x, y) => (x.d + '/' + x.files[0].p < y.d + '/' + y.files[0].p ? -1 : 1));
  sets.forEach((s, i) => { s.id = b + String(i + 1).padStart(3, '0'); for (const f of s.files) setsOut.push(`${s.id}\t${s.files.length}\t${f.p}`); });
  const near = (d) => { const out = []; let cur = d; for (let up = 0; up < 2 && cur.split('/').length >= 3; up++) { for (const t of tracked) if (dirOf(t) === cur && ext(t) === 'md' && !listed.has(t) && /README|RESULT|REPORT|STATE|SUMMARY|JUDGE|FINAL|BUILT|HANDBACK|PLAN|VERDICT/i.test(t)) out.push(up ? '../' + t.split('/').pop() : t.split('/').pop()); cur = dirOf(cur); } return out.slice(0, 6); };
  const render = (nd, nx) => { const L = [`# Batch ${b}: ${batches[b].length} files in ${sets.length} sets. Lists: A = data put back after the first deletion, C = cited only by old records, D = documents nothing points at.`]; let last = null;
    for (const s of sets) { if (s.d !== last) { last = s.d; const nr = near(s.d); L.push(`\n## ${s.d}/` + (nr.length ? `   (documents beside it, not on the list: ${nr.join(', ')})` : '')); }
      const kb = (s.files.reduce((t, f) => t + f.s, 0) / 1024).toFixed(1); const cls = [...new Set(s.files.map((f) => f.cls))].join('');
      if (s.files.length === 1) { const f = s.files[0]; L.push(`${s.id} | 1 file | ${kb} KB | list ${cls} | ${f.p.split('/').pop()} | ${head(f.p, DOC.has(ext(f.p)) ? nd : nx)}`); }
      else { const names = s.files.map((f) => f.p.split('/').pop()); L.push(`${s.id} | ${s.files.length} files | ${kb} KB | list ${cls} | like ${names.slice(0, 3).join(', ')} | first: ${head(s.files[0].p, nx)} | last: ${head(s.files[s.files.length - 1].p, Math.round(nx / 2))}`); } }
    return L.join('\n') + '\n'; };
  let nd = 300, nx = 220, text = render(nd, nx);
  while (Buffer.byteLength(text) > 92000 && nd > 90) { nd = Math.round(nd * 0.8); nx = Math.round(nx * 0.8); text = render(nd, nx); }
  writeFileSync(`${dir}/in/batch-${b}.txt`, text);
  summary.push(`${b}: ${String(batches[b].length).padStart(4)} files, ${String(sets.length).padStart(4)} sets, digest ${String(Math.round(Buffer.byteLength(text) / 1024)).padStart(4)} KB (heads ${nd}/${nx} chars), folders ${Object.keys(byDir).length}`);
}
writeFileSync(`${dir}/sets.tsv`, setsOut.join('\n') + '\n');
console.log(summary.join('\n'));

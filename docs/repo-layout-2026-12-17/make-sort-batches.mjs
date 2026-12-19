// The sort of 2026-12-19: what is still on the clean-up's lists, split for reading. Read-only on the repository.
// node make-sort-batches.mjs <output folder>
// Decided by script: a file whose bytes are also tracked at a path that is on no list is a copy (kind 3).
// The rest is written as batches, one per area, for a reader to sort by reading.
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
const out = process.argv[2]; const D = 'docs/repo-layout-2026-12-17';
const git = (...a) => execFileSync('git', ['-c', 'core.longpaths=true', ...a], { encoding: 'utf8', maxBuffer: 1 << 30 });
const tree = new Map(git('ls-tree', '-r', '-l', 'HEAD').split('\n').filter(Boolean).map((l) => { const m = /^\d+ blob ([0-9a-f]+)\s+(\d+)\t(.*)$/.exec(l); return m ? [m[3].replace(/^"|"$/g, ''), { h: m[1], s: +m[2] }] : null; }).filter(Boolean));
const list = (f) => readFileSync(`${D}/${f}`, 'utf8').split('\n').slice(1).filter(Boolean).map((l) => l.split('\t')[1]);
const still = (a) => a.filter((p) => tree.has(p));
const C = still(list('cited-by-records-only.tsv')), Dd = still(list('stale-document.tsv')), B = still(list('model-output.tsv'));
const A = still(list('stale-output.tsv')); // what was put back, and the 15 held
const src = new Map(); for (const p of A) src.set(p, 'A'); for (const p of Dd) src.set(p, 'D'); for (const p of C) src.set(p, 'C');
const onList = new Set([...src.keys(), ...B]);
const byHash = new Map(); for (const [p, v] of tree) { if (!byHash.has(v.h)) byHash.set(v.h, []); byHash.get(v.h).push(p); }
const copies = [], read = [];
for (const [p, cls] of src) { const v = tree.get(p); const twin = v.s > 0 ? byHash.get(v.h).find((q) => q !== p && !onList.has(q)) : null; if (twin) copies.push({ p, cls, twin, s: v.s }); else read.push({ p, cls, s: v.s }); }
const area = (p) => { const s = p.split('/'); if (p.startsWith('research-tree/build/')) return s.slice(0, 3).join('/'); if (p.startsWith('docs/program/')) return s.slice(0, 3).join('/'); return s.slice(0, 2).join('/'); };
const areas = {}; for (const r of read) (areas[area(r.p)] = areas[area(r.p)] || []).push(r);
const mb = (x) => (x / 1048576).toFixed(1); const sum = (a) => a.reduce((t, r) => t + r.s, 0);
console.log(`on the lists and still tracked: A ${A.length}, C ${C.length}, D ${Dd.length}, B ${B.length} (B is one group, not read)`);
console.log(`copies by hash (kind 3, by script): ${copies.length} files, ${mb(sum(copies))} MB`);
const cw = {}; for (const c of copies) { const k = area(c.p) + '  =  ' + area(c.twin); cw[k] = (cw[k] || 0) + 1; }
for (const [k, v] of Object.entries(cw).sort((a, b) => b[1] - a[1]).slice(0, 12)) console.log('     ', String(v).padStart(4), k);
console.log(`to be read: ${read.length} files, ${mb(sum(read))} MB`);
const rows = Object.entries(areas).map(([k, v]) => ({ k, n: v.length, s: sum(v), heads: v.reduce((t, r) => t + Math.min(r.s, 3000), 0) })).sort((a, b) => b.n - a.n);
for (const r of rows) console.log(String(r.n).padStart(6), mb(r.s).padStart(6), 'MB  heads', String(Math.round(r.heads / 1024)).padStart(5), 'KB ', r.k);
console.log('heads in all (first 3,000 bytes of each file):', Math.round(rows.reduce((t, r) => t + r.heads, 0) / 1024), 'KB');
mkdirSync(out, { recursive: true });
writeFileSync(`${out}/copies.tsv`, 'path\tlist\tsame bytes at\n' + copies.map((c) => `${c.p}\t${c.cls}\t${c.twin}`).join('\n') + '\n');
writeFileSync(`${out}/to-read.tsv`, 'path\tlist\tbytes\n' + read.map((r) => `${r.p}\t${r.cls}\t${r.s}`).join('\n') + '\n');

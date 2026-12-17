// Sorts the unprotected tracked files into classes from the output of count-pointers.mjs. Read-only on the repository.
// node count-pointers.mjs <folder>   writes <folder>/cited.tsv   (none|file|folder, bytes, path)
// node classify.mjs <folder>         writes the lists beside it and prints the summary
import { readFileSync, writeFileSync } from 'node:fs';
const dir = process.argv[2];
const L = readFileSync(dir + '/cited.tsv', 'utf8').split('\n').filter(Boolean).map((l) => { const [w, s, p] = l.split('\t'); return { w, s: +s, p }; });
// trees that are read by building them or by scanning a folder, so a missing pointer says nothing
const LIVE = [/^docs\/program\/monitor\/round9\/(rust|tool|migration|src)\//, /^research-tree\/(tcb|tools|e2e|spec)\//, /^research-tree\/model\/[^/]+$/, /^research-tree\/lane\/[^/]+\.mjs$/,
  /^research-tree\/build\/ctree-tester\//, /^docs\/program\/(hypotheses|learning)\//, /^harness-kit\//, /^tools\//, /^\.claude\//, /^library\//, /^\.github\//, /^migration\//, /^case-studies\//, /^handover\//, /^work\//, /^[^/]+$/];
const OUT_EXT = new Set(['png', 'jpg', 'jpeg', 'gif', 'log', 'json', 'jsonl', 'txt', 'gz', 'tsv', 'csv', 'bin', 'out', 'err', 'lock', 'tmp']);
const ext = (p) => (/\.([A-Za-z0-9]+)$/.exec(p) || [, ''])[1].toLowerCase();
const cls = (r) => {
  if (/^research-tree\/model\/results[^/]*\//.test(r.p)) return 'model-output';
  if (LIVE.some((x) => x.test(r.p))) return 'live';
  if (r.w !== 'none') return 'pointed';
  return OUT_EXT.has(ext(r.p)) ? 'stale-output' : 'stale-document';
};
const agg = {}; const lists = { 'stale-output': [], 'stale-document': [], 'model-output': [] }; const where = {};
for (const r of L) {
  const c = cls(r); const a = (agg[c] = agg[c] || { n: 0, s: 0 }); a.n++; a.s += r.s;
  if (lists[c]) { lists[c].push(`${r.s}\t${r.p}`); const k = c + '\t' + r.p.split('/').slice(0, r.p.startsWith('docs/program/') || r.p.startsWith('research-tree/build/') ? 3 : 2).join('/'); const b = (where[k] = where[k] || { n: 0, s: 0 }); b.n++; b.s += r.s; }
}
const mb = (x) => (x / 1048576).toFixed(1);
for (const [k, v] of Object.entries(agg)) console.log(String(v.n).padStart(6), mb(v.s).padStart(7) + ' MB', k);
for (const c of ['stale-output', 'stale-document']) {
  console.log('--', c);
  for (const [k, v] of Object.entries(where).filter(([k]) => k.startsWith(c + '\t')).sort((a, b) => b[1].n - a[1].n).slice(0, 26)) console.log(String(v.n).padStart(6), mb(v.s).padStart(6), k.split('\t')[1]);
}
for (const [c, l] of Object.entries(lists)) writeFileSync(`${dir}/${c}.tsv`, 'bytes\tpath\n' + l.join('\n') + '\n');

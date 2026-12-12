// count-authors.mjs: the authors' recorded change of each job (the packet count's whole-range records), by the count's
// own judge() and READINGS unchanged, both readings: the figures of graph.mjs on the places outside tests (the pass
// line's n) and on code places only, by places and by lines; and a compact extract of the places outside tests and the
// links between them with their class under each reading, for the plans to be set against (METHOD.md section 3).
// usage: node count-authors.mjs --record <records.jsonl from ../count/count-job.mjs> --job <job id> --out <folder>
//        -> <folder>/authors-<job>.json, AUTHORS.md   (paths made arguments; the original read the three whole-range records of the packet count)
import fs from 'node:fs'; import path from 'node:path';
import { figures } from './graph.mjs';
const A = process.argv.slice(2); const flag = (k) => { const i = A.indexOf(k); return i >= 0 ? A[i + 1] : null; };
if (!flag('--record') || !flag('--job') || !flag('--out') || A.includes('--help')) {
  console.log(['usage: node count-authors.mjs --record <records.jsonl> --job <job id> --out <folder>', '  Reads the record that count-job.mjs wrote for the job (the authors\' own change, counted) and writes authors-<job>.json and AUTHORS.md in the folder:', '  the ties between its places by the two readings (optimistic, safe) and the figures of the whole change (largest piece, ring, chain, width), the upper figure of a split.', '  Needs node only (no package).'].join('\n'));
  process.exit(0);
}
const { judge, READINGS } = await import('../count/v2/measures.mjs');
const OUT = path.resolve(flag('--out')); fs.mkdirSync(OUT, { recursive: true });
const lines = (n) => Math.max(1, n.add || 0);
const JOBS = [['record', flag('--job')]];
const RANK = { dep: 3, entry: 2 };
const md = ['# The authors\' recorded change of the three jobs, both readings (a count by a program; no model, no run)', '',
  'Records: the packet count\'s whole-range records (the .jsonl file count-job.mjs writes). Ties: links that `judge()` returns as class `dep`. Shares of places and of lines (added lines, at least 1 a place).', ''];
for (const [cb, job] of JOBS) {
  const rec = JSON.parse(fs.readFileSync(path.resolve(flag('--record')), 'utf8').trim().split(String.fromCharCode(10))[0]);
  if (rec.jobId !== job) throw new Error('not the job: ' + rec.jobId);
  const keep = rec.nodes.filter((n) => !n.test); const ix = new Map(keep.map((n, k) => [n.i, k]));
  const cls = new Map(); // "a,b" -> {optimistic, safe}
  const res = {};
  for (const rn of ['optimistic', 'safe']) {
    const decs = judge(rec, READINGS[rn]);
    for (const d of decs) { const a = ix.get(d.link.u), b = ix.get(d.link.v); if (a === undefined || b === undefined || a === b) continue;
      const k = a + ',' + b; const e = cls.get(k) || {}; if ((RANK[d.class] || 1) > (RANK[e[rn]] || 0)) e[rn] = d.class; cls.set(k, e); }
    for (const [vw, f] of [['ns', () => true], ['code', (n) => !n.conf]]) {
      const sub = keep.map((n, k) => [n, k]).filter(([n]) => f(n)); const six = new Map(sub.map(([, k], j) => [k, j]));
      const arcs = []; for (const [k, e] of cls) if (e[rn] === 'dep') { const [a, b] = k.split(',').map(Number); if (six.has(a) && six.has(b)) arcs.push([six.get(a), six.get(b)]); }
      const strip = (o) => Object.fromEntries(Object.entries(o).filter(([x]) => !x.startsWith('_')));
      res[rn + '|' + vw] = { byPlaces: strip(figures(sub.length, arcs, sub.map(() => 1))), byLines: strip(figures(sub.length, arcs, sub.map(([n]) => lines(n)))) };
    }
  }
  const nodes = keep.map((n, k) => ({ k, id: n.id, file: n.file, key: n.key, kind: n.kind, conf: !!n.conf, add: n.add || 0 }));
  const links = [...cls].map(([k, e]) => { const [a, b] = k.split(',').map(Number); return [a, b, e.optimistic || 'none', e.safe || 'none']; });
  fs.writeFileSync(path.join(OUT, `authors-${job}.json`), JSON.stringify({ job, nodes, links, figures: res }));
  md.push(`## ${job} (${keep.length} places outside tests, ${keep.filter((n) => !n.conf).length} code places; ${links.length} links between them)`, '',
    '| reading, view | largest piece | largest ring | heaviest chain (ring whole) | longest chain, steps | pieces | width | (by lines: piece / ring / chain) |', '|---|---|---|---|---|---|---|---|');
  const pc = (x) => Math.round(x * 100) + ' %';
  for (const [k, r] of Object.entries(res)) { const p = r.byPlaces, l = r.byLines;
    md.push(`| ${k.replace('|ns', ', outside tests').replace('|code', ', code only')} | ${pc(p.pieceShare)} | ${pc(p.ringShare)} | ${pc(p.chainShare)} | ${p.steps} | ${p.pieces} | ${p.width} | ${pc(l.pieceShare)} / ${pc(l.ringShare)} / ${pc(l.chainShare)} |`); }
  md.push('', 'Sample keys: ' + nodes.filter((n) => !n.conf).slice(0, 12).map((n) => '`' + n.id + '`').join(', '), '');
  console.log(job, 'done');
}
fs.writeFileSync(path.join(OUT, 'AUTHORS.md'), md.join('\n') + '\nDONE\n');
console.log(md.join('\n'));
var DONE
DONE

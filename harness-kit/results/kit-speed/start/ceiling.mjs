// Kit start round, 1 December 2026 (designer session 470516f5). Time-weighted speed-up of the speed-first design and of
// the approach's own ceiling over all held jobs, and what the ceiling is made of. Reads ../per-job-fast.json (the judged
// run's rows: W, F, p, a, c, Tlim, T, bT). No simulation, no model. Run: node start/ceiling.mjs > start/ceiling.txt
import fs from 'node:fs'; import path from 'node:path'; import { fileURLToPath } from 'node:url';
const HERE = path.dirname(fileURLToPath(import.meta.url));
const r = JSON.parse(fs.readFileSync(path.join(HERE, '..', 'per-job-fast.json'), 'utf8')).rows;
const bins = [[0, 7], [7, 20], [20, 40], [40, 98], [98, 240], [240, 1e9]], nm = ['under 7', '7-20', '20-40', '40-98', '98-240', 'over 240', 'all'];
const S = (a, f) => a.reduce((s, x) => s + f(x), 0), f2 = (x) => x.toFixed(2), pc = (x) => (100 * x).toFixed(0) + ' %';
const Wall = S(r, (x) => x.W);
console.log('Every figure below is arithmetic in the earlier picture of a job (a start, equal pieces of one file each, a check).');
console.log("It is sized on the owner's own past jobs. It is not a limit of the problem and not a test.");
console.log('Rows with fast output are not shown: the owner ruled fast output out.');
console.log('size (min) | jobs | hours | share of all hours | before | design | ceiling | front F / W | F / T_lim | ceiling: front halved | no session cap | pieces twice as fine | no front, twice as fine, no cap');
for (let k = 0; k < 7; k++) {
  const g = k < 6 ? r.filter((x) => x.W / 60 >= bins[k][0] && x.W / 60 < bins[k][1]) : r;
  const W = S(g, (x) => x.W), T = S(g, (x) => x.T), bT = S(g, (x) => x.bT), TL = S(g, (x) => x.Tlim), F = S(g, (x) => x.F);
  const lim = (fn) => f2(W / S(g, (x) => Math.min(x.W, fn(x))));
  console.log([nm[k], g.length, (W / 3600).toFixed(1), pc(W / Wall), f2(W / bT), f2(W / T), f2(W / TL), pc(F / W), pc(F / TL),
    lim((x) => x.F / 2 + Math.ceil(x.p / 20) * x.a + x.c), lim((x) => x.F + x.a + x.c), lim((x) => x.F + Math.ceil(x.p / 10) * x.a / 2 + x.c), lim((x) => x.a / 2 + x.c)].join(' | '));
}
console.log('jobs with one written file: ' + r.filter((x) => x.p <= 1).length + ' of ' + r.length + ', ' + pc(S(r.filter((x) => x.p <= 1), (x) => x.W) / Wall) + ' of all hours');

// ---- Second table: the ceiling of each lever, alone and together, weighted by time (calculated from counts; no run).
const cls = (x) => bins.findIndex((b) => x.W / 60 >= b[0] && x.W / 60 < b[1]);
const rounds = (x, cap = 20, fine = 1) => Math.ceil(x.p * fine / cap) * x.a / fine;
const L = [
  ['the design as simulated', (x) => x.T],
  ['ceiling of the design (T_lim)', (x) => x.F + rounds(x) + x.c],
  ['front beside the pieces', (x) => Math.max(x.F, rounds(x)) + x.c],
  ['pieces twice as fine', (x) => x.F + rounds(x, 20, 2) + x.c],
  ['no limit on sessions', (x) => x.F + x.a + x.c],
  ['front beside + twice as fine', (x) => Math.max(x.F, rounds(x, 20, 2)) + x.c],
  ['front beside + twice as fine + no limit', (x) => Math.max(x.F, x.a / 2) + x.c],
];
console.log('\nlever (ceiling, weighted by time) | ' + nm.join(' | '));
for (const [name, fn] of L) console.log(name + ' | ' + nm.map((_, k) => { const g = k < 6 ? r.filter((x) => cls(x) === k) : r; return f2(S(g, (x) => x.W) / S(g, (x) => Math.min(x.W, fn(x)))); }).join(' | '));

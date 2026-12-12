// Count 11 (spec: fast/A-TAIL.md section 5). Siblings = writing helpers of one job, description equal once digits
// and count 2's retry words are removed (nd), same agent type and model. Concurrent = chained spawns, each within 60 s of the previous.
// (1) ICC of log start (one-way random effects, k0), 90 % interval by resampling groups (seed 11, 2000). (2) work spread in groups >= 3.
import { loadThreads, buildJobs, span, firstWriteT, threadActive, out, q, r1 } from './lib.mjs';
const nd = (d) => String(d || '').toLowerCase().replace(/\b(retry|again|redo|re-?run|second|fix|repair|continue[sd]?|resume[sd]?|v\d+|round \d+|part \d+|\d+)\b/g, '').replace(/[^a-z]+/g, ' ').trim();
const T = loadThreads(); const J = buildJobs(T);
const sib = [], conc = [];
for (const j of J) {
  const hs = j.helpers.map(h => ({ h, s: span(h), fw: firstWriteT(h) })).filter(x => x.s && x.fw !== null && x.h.spawn);
  const by = new Map();
  for (const x of hs) { const d = nd(x.h.meta?.description); if (d.length <= 3) continue; const k = d + '|' + (x.h.meta?.agentType || '') + '|' + (x.h.meta?.model || x.h.msgs[0]?.[2] || ''); if (!by.has(k)) by.set(k, []); by.get(k).push(x); }
  for (const g of by.values()) {
    if (g.length < 2) continue; g.sort((a, b) => a.h.spawn[0] - b.h.spawn[0]);
    let cur = [g[0]];
    const flush = () => { if (cur.length >= 2) conc.push(cur); cur = []; };
    for (let i = 1; i < g.length; i++) { if (g[i].h.spawn[0] - g[i - 1].h.spawn[0] <= 60e3) cur.push(g[i]); else { flush(); cur = [g[i]]; } }
    flush(); sib.push(g);
  }
}
const start = (x) => Math.log(Math.max(1, (x.fw - x.s[0]) / 1e3));
const icc = (groups) => { const g = groups.length; const N = groups.reduce((a, v) => a + v.length, 0); const gm = groups.map(v => v.reduce((a, b) => a + b, 0) / v.length); const gr = groups.reduce((a, v) => a + v.reduce((x, y) => x + y, 0), 0) / N;
  const ssb = groups.reduce((a, v, i) => a + v.length * (gm[i] - gr) ** 2, 0), ssw = groups.reduce((a, v, i) => a + v.reduce((s, y) => s + (y - gm[i]) ** 2, 0), 0);
  const msb = ssb / (g - 1), msw = ssw / (N - g), k0 = (N - groups.reduce((a, v) => a + v.length ** 2, 0) / N) / (g - 1); return (msb - msw) / (msb + (k0 - 1) * msw); };
const vals = conc.map(g => g.map(start));
let seed = 11; const rnd = () => { seed = (seed * 1664525 + 1013904223) >>> 0; return seed / 2 ** 32; };
const point = icc(vals), bs = [];
for (let b = 0; b < 2000; b++) { const s = vals.map(() => vals[Math.floor(rnd() * vals.length)]); const v = icc(s); if (Number.isFinite(v)) bs.push(v); }
const lo = q(bs, 0.05), hi = q(bs, 0.95);
const ratios = [], big = [];
for (const g of sib.filter(g => g.length >= 3)) {
  const a = g.map(x => { const Tg = threadActive(x.h), t = threadActive(x.h, -Infinity, x.fw); return Math.max(0, Tg - t); });
  const m = q(a, 0.5); if (!(m > 0)) continue; big.push(a.length); a.forEach(v => ratios.push(v / m));
  big[big.length - 1] = { n: a.length, maxOverMed: Math.max(...a) / m };
}
const mx = big.map(b => b.maxOverMed);
const summary = {
  siblingGroups: sib.length, siblingHelpers: sib.reduce((a, g) => a + g.length, 0),
  icc: { value: +point.toFixed(3), lo90: +lo.toFixed(3), hi90: +hi.toFixed(3), nGroups: vals.length, nHelpers: vals.reduce((a, v) => a + v.length, 0), bootstrapValid: bs.length },
  spread: { nGroups: big.length, nHelpers: ratios.length, p10: r1(q(ratios, 0.1) * 100) / 100, p90: r1(q(ratios, 0.9) * 100) / 100, maxOverMedian: { median: r1(q(mx, 0.5) * 100) / 100, max: r1(Math.max(...mx) * 100) / 100 } },
};
out('count11-concurrent', { summary });

// Every held job, not the class medians: the design's predicted gain (queue, expected redo, measured start) against the
// job's own pass line, from the job's own W, F, p and c (count 7's 558 writing jobs). Answers whether the design holds
// across job sizes or only at the three class medians. Designer session 470516f5, 1 December 2026. The simulation
// functions are check-speed.mjs lines 23-50, copied by this file's build step with N cut to 2,000 per job.
import fs from 'node:fs'; import path from 'node:path'; import { fileURLToPath } from 'node:url';
const HERE = path.dirname(fileURLToPath(import.meta.url));
const OUT = (n) => JSON.parse(fs.readFileSync(path.join(HERE, 'measure/out', n + '.json'), 'utf8'));
const START_FRESH = OUT('count5-start').summary.all.seconds; const TAU_FORK = 34;
const q = OUT('count2-redo').summary.all.perHelper.anyStrict; const RHO = OUT('count2b-redo-size').summary.pairs.all.after.mean;
function lcg(seed) { let x = seed >>> 0; return () => ((x = (Math.imul(x, 1664525) + 1013904223) >>> 0) / 4294967296); }
function queueRun(W, F, p, P, c, start, qq, N = 2000, less = 0) {
  const a = (W - F) / p - less, rnd = lcg(12345); let sumT = 0, sumPaid = 0;
  for (let j = 0; j < N; j++) {
    const free = Array.from({ length: P }, (_, i) => (i === 0 ? F : F + start)); let paid = F + (P - 1) * start, last = F;
    const plan = Array.from({ length: p }, () => ({ size: a, rel: 0, holder: -1 })); const redo = [];
    while (plan.length || redo.length) {
      let k = 0; for (let i = 1; i < P; i++) if (free[i] < free[k]) k = i; const tf = free[k];
      let item = null, cost = 0;
      const rd = redo.filter(r => r.rel <= tf).sort((x, y) => x.rel - y.rel)[0];
      if (rd) { const own = Math.max(free[rd.holder], rd.rel) + rd.size, here = tf + (rd.holder === k ? 0 : start) + rd.size; if (rd.holder === k || here <= own) { item = rd; cost = rd.holder === k ? 0 : start; redo.splice(redo.indexOf(rd), 1); } }
      if (!item && plan.length) item = plan.shift();
      if (!item) { if (rd) free[k] = Math.max(tf, free[rd.holder]) + 1e-6; else free[k] = Math.max(tf, Math.min(...redo.map(r => r.rel))); continue; }
      const f = tf + cost + item.size; free[k] = f; paid += cost + item.size; last = Math.max(last, f);
      if (rnd() < qq) redo.push({ size: RHO * a, rel: f + c, holder: k });
    }
    sumT += last + c; sumPaid += paid + c;
  }
  return { t: sumT / N, paid: sumPaid / N };
}
function at(W, F, grain, c, start) {
  const span = F + (W - F) / grain + c; const P = Math.max(1, Math.min(grain, Math.floor(W / span)));
  const line = Math.max(1, W / (W / P + span)); if (P === 1) return { P, line, gain: 1, gainRedo: 1, gainFork: 1, worst: 1, eff: 1, paid: 1 };
  const Ps = Math.ceil(grain / Math.ceil(grain / P));   // the fewest sessions with the same number of rounds (A1)
  const t0 = queueRun(W, F, grain, Ps, c, start, 0, 1).t, r = queueRun(W, F, grain, Ps, c, start, q), rf = queueRun(W, F, grain, Ps, c, start, q, 2000, TAU_FORK);
  const worst = t0 + start + (W - F) / grain + c;       // one whole part redone from nothing after the last landing
  return { P: Ps, line, gain: W / t0, gainRedo: W / r.t, gainFork: W / rf.t, worst: W / worst, eff: W / r.t / Ps, paid: r.paid / W };
}
const rows = OUT('count7-fourhour').rows.map((j) => { const r = at(j.W, j.F, Math.max(1, j.p), j.c, START_FRESH); return { cls: j.cls, W: j.W, tests: j.c > 0, split: r.P > 1, line: r.line, gain: r.gainRedo, meets: r.gainRedo >= r.line - 1e-9, eff: r.eff, paid: r.paid }; });
const bins = [[0, 5], [5, 12.6], [12.6, 40], [40, 98], [98, 240], [240, 1e9]];
const sum = (rs) => { const s = rs.filter((r) => r.split); const med = (a) => { const b = [...a].sort((x, y) => x - y); return b.length ? +b[Math.floor(b.length / 2)].toFixed(2) : null; };
  return { jobs: rs.length, split: s.length, meetsAll: +(rs.filter((r) => r.meets).length / Math.max(1, rs.length)).toFixed(3), meetsSplit: +(s.filter((r) => r.meets).length / Math.max(1, s.length)).toFixed(3), medGainSplit: med(s.map((r) => r.gain)), medLineSplit: med(s.map((r) => r.line)), effUnderHalf: s.filter((r) => r.eff < 0.5).length, paidOver2: s.filter((r) => r.paid > 2).length }; };
const res = { all: sum(rows), tests: sum(rows.filter((r) => r.tests)), noTests: sum(rows.filter((r) => !r.tests)), byMinutes: Object.fromEntries(bins.map(([a, b]) => [`${a}-${b === 1e9 ? 'up' : b} min`, sum(rows.filter((r) => r.W / 60 >= a && r.W / 60 < b))])) };
fs.writeFileSync(path.join(HERE, 'per-job.json'), JSON.stringify({ res, rows }, null, 1)); console.log(JSON.stringify(res, null, 1));

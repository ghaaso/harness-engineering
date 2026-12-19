// Count 10 (other terms of the time model). (a) Tool calls that came back as errors, the ones answered within 1.5 s
// (refused before running: a hook, a permission rule or a bad input), and the model time spent on the next step: work
// that W carries and a split does not remove. (b) Compactions: how many per job class and how long each took (the gap
// from the last event before the boundary to the boundary): a cost on the span of long sessions, and a forked helper
// starting at a large lead window reaches it sooner.
import { loadThreads, buildJobs, SIZE, CLASSES, jobActive, events, stats, out } from './lib.mjs';
const T = loadThreads(); const J = buildJobs(T);
let calls = 0, err = 0, fast = 0; const react = [];
for (const th of T) { const rm = new Map(th.res.map(r => [r[1], r])); for (const u of th.uses) { const r = rm.get(u[1]); if (!r) continue; calls++; if (!r[2]) continue; err++; if (r[0] - u[0] < 1500) fast++; const nx = th.msgs.find(m => m[0] > r[0]); if (nx && nx[0] - r[0] < 30 * 60e3) react.push((nx[0] - r[0]) / 1e3); } }
const comp = []; const perJob = [];
for (const j of J) { const th = j.main; const cs = th.compacts.filter(t => t >= j.t0 && t < j.t1); const W = jobActive(j);
  for (const t of cs) { const ev = events(th, j.t0, t); if (ev.length) comp.push((t - ev[ev.length - 1]) / 1e3); }
  perJob.push({ cls: SIZE(W), n: cs.length, W }); }
for (const h of T.filter(t => t.agent)) for (const t of h.compacts) { const ev = events(h, -Infinity, t); if (ev.length) comp.push((t - ev[ev.length - 1]) / 1e3); }
out('count10-other', { summary: { toolCalls: calls, errorShare: +(err / calls).toFixed(3), refusedFastShareOfErrors: +(fast / Math.max(1, err)).toFixed(3), modelSecondsAfterError: stats(react),
  compactionSeconds: stats(comp), compactions: comp.length, perClass: Object.fromEntries(CLASSES.map(c => { const rs = perJob.filter(r => r.cls === c); return [c, { jobs: rs.length, withCompaction: rs.filter(r => r.n).length, perActiveHour: +(rs.reduce((a, r) => a + r.n, 0) / Math.max(1, rs.reduce((a, r) => a + r.W, 0) / 3600)).toFixed(3) }]; })) } });

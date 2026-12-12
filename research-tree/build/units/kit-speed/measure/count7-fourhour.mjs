// Count 7 (the 4-hour class): W, F, files and test time with a job's active time counted over all its threads (the main
// session plus every helper), so jobs whose work ran in helpers are sized by their whole work; the line per class
// recomputed as ../check-speed.mjs does (medians of W, F, p, c; c over jobs that ran tests), beside the main-only figures.
import fs from 'node:fs'; import path from 'node:path'; import { fileURLToPath } from 'node:url';
import { loadThreads, buildJobs, writes, SIZE, CLASSES, jobActive, threadActive, frontOf, firstWriteT, resMap, lineOf, med, out } from './lib.mjs';
const T = loadThreads(); const J = buildJobs(T); const rows = [];
for (const j of J) {
  const threads = [j.main, ...j.helpers]; const files = new Set(threads.flatMap(th => writes(th, j.t0, j.t1))); if (!files.size) continue;
  const Wm = jobActive(j); const Wall = Wm + j.helpers.reduce((a, h) => a + threadActive(h), 0);
  const fws = threads.map(th => firstWriteT(th, j.t0, j.t1)).filter(x => x !== null); const fw = fws.length ? Math.min(...fws) : null; const F = frontOf(j, fw);
  let c = 0; for (const th of threads) { const rm = resMap(th); for (const u of th.uses) if (u[3] === 'test' && u[0] >= j.t0 && u[0] < j.t1) { const r = rm.get(u[1]); if (r) c += Math.min(1800, (r[0] - u[0]) / 1e3); } }
  rows.push({ cls: SIZE(Wall), clsMain: SIZE(Wm), W: Wall, Wm, F, p: files.size, c, helpers: j.helpers.length });
}
const HERE = path.dirname(fileURLToPath(import.meta.url)); const orig = JSON.parse(fs.readFileSync(path.join(HERE, '..', 'time-split.json'), 'utf8')).summary;
const summary = {};
for (const cls of CLASSES) {
  const rs = rows.filter(r => r.cls === cls); const W = med(rs.map(r => r.W)), F = med(rs.map(r => r.F)), p = med(rs.map(r => r.p)), c = med(rs.filter(r => r.c > 0).map(r => r.c)) ?? 0;
  summary[cls] = { jobs: rs.length, withHelpers: rs.filter(r => r.helpers).length, movedUpFromMainOnlyClass: rs.filter(r => r.clsMain !== cls).length, W: Math.round(W), F: Math.round(F), p, c: Math.round(c), tests: lineOf(W, F, p, c), noTests: lineOf(W, F, p, 0),
    mainOnlyBefore: { jobs: orig[cls].jobs, W: Math.round(orig[cls].medianActive), F: Math.round(orig[cls].medianFront), p: orig[cls].medianFiles, c: Math.round(orig[cls].medianTestSeconds ?? 0) } };
}
out('count7-fourhour', { summary, rows });

// Count 8 (width actually reached): the most helpers running at once per job (over their first and last events), the
// child sessions a job started, and any refusal: helper and session starts whose result was an error (the text of the
// error is not in the cache, so a refusal at the 20 limit cannot be told from another refusal here).
import { loadThreads, buildJobs, span, SIZE, CLASSES, jobActive, resMap, stats, out } from './lib.mjs';
const T = loadThreads(); const J = buildJobs(T); const rows = [];
for (const j of J) {
  const ev = []; for (const h of j.helpers) { const s = span(h); if (s) { ev.push([s[0], 1]); ev.push([s[1], -1]); } }
  ev.sort((a, b) => a[0] - b[0] || a[1] - b[1]); let cur = 0, max = 0; for (const [, d] of ev) { cur += d; max = Math.max(max, cur); }
  let spawnErr = 0, spawns = 0, sess = 0, sessErr = 0;
  for (const th of [j.main, ...j.helpers]) { const rm = resMap(th); for (const u of th.uses) { if (u[0] < j.t0 || u[0] >= j.t1) continue; const r = rm.get(u[1]);
    if (u[3] === 'helper') { spawns++; if (r && r[2]) spawnErr++; } if (/start_session$/.test(u[2])) { sess++; if (r && r[2]) sessErr++; } } }
  if (spawns || sess) rows.push({ cls: SIZE(jobActive(j)), max, spawns, spawnErr, sess, sessErr });
}
const by = (rs) => ({ jobs: rs.length, maxAtOnce: stats(rs.map(r => r.max)), max: Math.max(0, ...rs.map(r => r.max)), shareAtLeast5: +(rs.filter(r => r.max >= 5).length / Math.max(1, rs.length)).toFixed(3), shareAtLeast10: +(rs.filter(r => r.max >= 10).length / Math.max(1, rs.length)).toFixed(3), atLeast20: rs.filter(r => r.max >= 20).length,
  spawns: rs.reduce((a, r) => a + r.spawns, 0), spawnErrors: rs.reduce((a, r) => a + r.spawnErr, 0), sessionStarts: rs.reduce((a, r) => a + r.sess, 0), sessionStartErrors: rs.reduce((a, r) => a + r.sessErr, 0) });
out('count8-width', { summary: { all: by(rows), ...Object.fromEntries(CLASSES.map(c => [c, by(rows.filter(r => r.cls === c))])) }, rows });

// Count 12 (helper B of the speed-first round, 1 December 2026), held transcripts only, no run, no model.
// 12a naming: jobs with 2+ first-wave writing helpers of the lead (spawned before the first writing helper ended). Each
//   spawn as the lead's active seconds from the job's start, against F (count 7: to the first write of any thread). Spawns
//   within 2 s are one burst; the burst's time d (from the lead's last tool result or prompt before it) is split over its
//   briefs by prompt length, giving each brief's as-named instant. Per job: first-to-last naming gap, mean and max saving
//   against all named at the last spawn; seconds per brief and per 1K characters (an upper value: d includes thinking).
// 12b shared reading: per writing helper, Read calls before its first write, each weighted by the time to its next call;
//   the share (calls, time) on files its spawner read in the job before the spawn, and on files a sibling read before
//   its own first write; the share of pre-write time in reads at all.
// 12c c_run: per count-7 row, the longest test command and the longest full one (count 9's split), joined by W and p.
import fs from 'node:fs'; import path from 'node:path'; import { fileURLToPath } from 'node:url';
import { loadThreads, buildJobs, span, writes, firstWriteT, frontOf, resMap, notifMap, norm, med, q as qu, r1, out } from './lib.mjs';
const T = loadThreads(); const J = buildJobs(T); const NM = notifMap(T);
const st = (a) => ({ n: a.length, p10: r1(qu(a, 0.1)), p25: r1(qu(a, 0.25)), med: r1(med(a)), p75: r1(qu(a, 0.75)), p90: r1(qu(a, 0.9)), mean: a.length ? r1(a.reduce((x, y) => x + y, 0) / a.length) : null });
const SINGLE = /(\.test\.(m?js|ts|tsx|jsx)|_test\.(py|go|rs)|\btest_\w+\.py|\.spec\.\w+|--test-name-pattern|--grep\b|\s-t\s|\s-k\s|::\w|--filter\b|--testNamePattern|--only\b|\bselftest\.mjs)/;
const A = [], B = [], C = [], perBrief = [], per1k = [];
for (const j of J) {
  const threads = [j.main, ...j.helpers]; if (!threads.some((th) => writes(th, j.t0, j.t1).length)) continue;
  const fws = threads.map((th) => firstWriteT(th, j.t0, j.t1)).filter((x) => x !== null); const F = frontOf(j, fws.length ? Math.min(...fws) : null);
  // 12c
  let c = 0, longest = 0, longestFull = 0, n = 0;
  for (const th of threads) { const rm = resMap(th); for (const u of th.uses) { if (u[3] !== 'test' || u[0] < j.t0 || u[0] >= j.t1) continue; const r = rm.get(u[1]); if (!r) continue; n++;
    c += Math.min(1800, (r[0] - u[0]) / 1e3); const nt = NM.get(u[1]); const end = nt ? nt[0] : (u[5]?.bg ? null : r[0]); if (!end) continue; const s = Math.min(1800, (end - u[0]) / 1e3);
    longest = Math.max(longest, s); if (!SINGLE.test(u[5]?.cmd || '')) longestFull = Math.max(longestFull, s); } }
  C.push({ W: threads === null ? 0 : null, p: new Set(threads.flatMap((th) => writes(th, j.t0, j.t1))).size, F, c, longest, longestFull, nTests: n, main: j.main, j });
  // 12a
  const hs = j.helpers.filter((h) => h.parent === j.main && h.spawn && firstWriteT(h) !== null && span(h)).sort((x, y) => x.spawn[0] - y.spawn[0]);
  if (hs.length >= 2) {
    const firstEnd = Math.min(...hs.map((h) => span(h)[1])); const w1 = hs.filter((h) => h.spawn[0] < firstEnd);
    if (w1.length >= 2) {
      const groups = []; for (const h of w1) { const g = groups[groups.length - 1]; if (g && h.spawn[0] - g.t <= 2000) g.hs.push(h); else groups.push({ t: h.spawn[0], hs: [h] }); }
      const bounds = [j.t0, ...j.main.res.map((r) => r[0])].sort((x, y) => x - y); const named = [];
      for (const g of groups) {
        const prev = Math.max(...bounds.filter((t) => t < g.t - 500), j.t0); const d = Math.min(1800, (g.t - prev) / 1e3); const tA = frontOf(j, g.t);
        const L = g.hs.map((h) => Math.max(1, h.spawn[5]?.plen || 1)); const tot = L.reduce((x, y) => x + y, 0); let cum = 0;
        g.hs.forEach((h, i) => { cum += L[i]; named.push(tA - d * (1 - cum / tot)); });
        if (g.hs.length >= 2) { perBrief.push(d / g.hs.length); if (tot > 100) per1k.push(d / (tot / 1000)); }
      }
      const last = frontOf(j, w1[w1.length - 1].spawn[0]); const sav = named.map((t) => last - t);
      A.push({ k: w1.length, bursts: groups.length, inOneBurst: groups.length === 1, F: r1(F), firstSpawn: r1(frontOf(j, w1[0].spawn[0])), lastSpawn: r1(last), gap: r1(last - Math.min(...named)), meanSave: r1(sav.reduce((x, y) => x + y, 0) / sav.length), maxSave: r1(Math.max(...sav)) });
    }
  }
  // 12b
  const firstReads = new Map();
  for (const h of j.helpers) { const fw = firstWriteT(h); firstReads.set(h, new Set(h.uses.filter((u) => u[3] === 'read' && (fw === null || u[0] < fw)).map((u) => norm(u[4][0], h.cwd)).filter(Boolean))); }
  for (const h of j.helpers) {
    const fw = firstWriteT(h), s = span(h); if (fw === null || !s || !h.spawn || !h.parent) continue;
    const pre = h.uses.filter((u) => u[0] < fw).sort((x, y) => x[0] - y[0]); const total = (fw - s[0]) / 1e3; if (!(total > 0)) continue;
    const lead = new Set(h.parent.uses.filter((u) => u[3] === 'read' && u[0] >= j.t0 && u[0] < h.spawn[0]).map((u) => norm(u[4][0], h.parent.cwd)).filter(Boolean));
    const sib = new Set(); for (const g of j.helpers) if (g !== h) for (const f of firstReads.get(g)) sib.add(f);
    let rd = 0, rdT = 0, lc = 0, lT = 0, sc = 0, sT = 0;
    pre.forEach((u, i) => { if (u[3] !== 'read') return; const f = norm(u[4][0], h.cwd); const dt = Math.min(600, ((i + 1 < pre.length ? pre[i + 1][0] : fw) - u[0]) / 1e3);
      rd++; rdT += dt; if (lead.has(f)) { lc++; lT += dt; } if (sib.has(f)) { sc++; sT += dt; } });
    B.push({ total: r1(total), reads: rd, readTimeShare: rdT / total, leadCalls: rd ? lc / rd : 0, leadTime: lT / total, sibCalls: rd ? sc / rd : 0, sibTime: sT / total, siblings: j.helpers.length - 1 });
  }
}
// 12c joined to count 7's rows by p and W (count 7 sums each thread's active time; recomputed here the same way)
const HERE = path.dirname(fileURLToPath(import.meta.url)); const c7 = JSON.parse(fs.readFileSync(path.join(HERE, 'out', 'count7-fourhour.json'), 'utf8')).rows;
const { jobActive, threadActive } = await import('./lib.mjs');
for (const r of C) { r.W = jobActive(r.j) + r.j.helpers.reduce((a, h) => a + threadActive(h), 0); delete r.j; delete r.main; }
const key = (W, p) => `${Math.round(W)}|${p}`; const byKey = new Map(C.map((r) => [key(r.W, r.p), r]));
const cRun = c7.map((r) => { const m = byKey.get(key(r.W, r.p)); return m ? { matched: true, c: r1(r.c), longest: r1(m.longest), longestFull: r1(m.longestFull), nTests: m.nTests } : { matched: false, c: r1(r.c) }; });
const tested = cRun.filter((r) => r.matched && r.c > 0), withFull = tested.filter((r) => r.longestFull > 0);
const summary = {
  a_naming: { jobs: A.length, oneBurstShare: r1(100 * A.filter((r) => r.inOneBurst).length / Math.max(1, A.length)), helpersWave1: st(A.map((r) => r.k)), F: st(A.map((r) => r.F)), firstSpawn: st(A.map((r) => r.firstSpawn)), lastSpawn: st(A.map((r) => r.lastSpawn)),
    lastSpawnOverF: st(A.filter((r) => r.F > 0).map((r) => r.lastSpawn / r.F)), namingGap: st(A.map((r) => r.gap)), meanSave: st(A.map((r) => r.meanSave)), maxSave: st(A.map((r) => r.maxSave)), secondsPerBrief: st(perBrief), secondsPer1kChars: st(per1k) },
  b_sharedReading: { helpers: B.length, withSiblings: B.filter((r) => r.siblings > 0).length, readTimeShare: st(B.map((r) => r.readTimeShare)), leadSharedCalls: st(B.map((r) => r.leadCalls)), leadSharedTime: st(B.map((r) => r.leadTime)),
    siblingSharedCalls: st(B.filter((r) => r.siblings > 0).map((r) => r.sibCalls)), siblingSharedTime: st(B.filter((r) => r.siblings > 0).map((r) => r.sibTime)) },
  c_run: { count7Rows: c7.length, matched: cRun.filter((r) => r.matched).length, withTests: tested.length, withFullRun: withFull.length, c: st(tested.map((r) => r.c)), longest: st(tested.map((r) => r.longest)), longestFull: st(withFull.map((r) => r.longestFull)), fullOverC: st(withFull.map((r) => r.longestFull / r.c)) },
};
out('count12-path', { summary, naming: A, reading: B, cRun });

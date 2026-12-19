// Count 6 (the token line of D61): tokens per call against the context it re-reads, main sessions and helpers; the lead's
// window at each helper's start (what a forked helper would begin with); and, per writing helper, the tokens a fork would
// have paid to its first write: for each of its calls up to that write, the lead's window plus the helper's own growth
// since its first call plus its output, against what the fresh helper paid.
import { loadThreads, buildJobs, span, firstWriteT, ctxOf, stats, out } from './lib.mjs';
const T = loadThreads(); buildJobs(T);
const BINS = [[0, 50e3], [50e3, 100e3], [100e3, 200e3], [200e3, 400e3], [400e3, 1.1e6]];
const bin = (msgs) => Object.fromEntries(BINS.map(([a, b]) => { const ms = msgs.filter(m => ctxOf(m) >= a && ctxOf(m) < b); const cr = ms.reduce((x, m) => x + m[5], 0), cx = ms.reduce((x, m) => x + ctxOf(m), 0); return [`${a / 1e3}-${b / 1e3}K`, { calls: ms.length, tokPerCallK: stats(ms.map(m => (ctxOf(m) + m[6]) / 1e3)).med, outK: stats(ms.map(m => m[6] / 1e3)).med, cacheReadShare: +(cr / Math.max(1, cx)).toFixed(3) }]; }));
const mainMsgs = T.filter(t => !t.agent).flatMap(t => t.msgs), helpMsgs = T.filter(t => t.agent).flatMap(t => t.msgs);
const lead = [], pred = [];
for (const h of T) {
  if (!h.agent || !h.parent || !h.spawn) continue; const pm = h.parent.msgs.filter(m => m[0] <= h.spawn[0]); if (!pm.length) continue;
  const L = ctxOf(pm[pm.length - 1]); lead.push(L);
  const fw = firstWriteT(h); if (fw === null || !h.msgs.length) continue; const ms = h.msgs.filter(m => m[0] <= fw); const c0 = ctxOf(h.msgs[0]);
  const fresh = ms.reduce((a, m) => a + ctxOf(m) + m[6], 0); const fork = ms.reduce((a, m) => a + L + Math.max(0, ctxOf(m) - c0) + m[6], 0);
  pred.push({ L, fresh, fork, calls: ms.length });
}
out('count6-tokens', { summary: { mainCalls: mainMsgs.length, helperCalls: helpMsgs.length, main: bin(mainMsgs), helpers: bin(helpMsgs), leadWindowAtSpawnK: stats(lead.map(x => x / 1e3)), helperFirstCallWindowK: stats(T.filter(t => t.agent && t.msgs.length).map(t => ctxOf(t.msgs[0]) / 1e3)),
  toFirstWrite: { helpers: pred.length, freshM: stats(pred.map(p => p.fresh / 1e6)), forkPredictedM: stats(pred.map(p => p.fork / 1e6)), ratioForkOverFresh: stats(pred.map(p => p.fork / p.fresh)), callsToFirstWrite: stats(pred.map(p => p.calls)) } } });

// Count 13 (kit start round, 1 December 2026): what a helper's time from first event to first write is made of, and the
// lead's counterpart. Held transcripts only. Population: count 5's (helpers with a first write). Time inside the phase
// is swept: an instant with a call in flight is tool time (split equally among the kinds in flight), any other instant
// is model time, given to the turn (message id) that owns the next call (or the first write).
import { loadThreads, buildJobs, span, firstWriteT, events, active, norm, ctxOf, out, GAP } from './lib.mjs';
const T = loadThreads(); const jobs = buildJobs(T);
const pct = (a, x) => { if (!a.length) return null; const b = [...a].sort((u, v) => u - v); return b[Math.min(b.length - 1, Math.floor(x * b.length))]; };
const rd = (x, d = 1) => x === null || x === undefined ? null : +x.toFixed(d);
const S = (a, d = 1) => ({ n: a.length, med: rd(pct(a, .5), d), p25: rd(pct(a, .25), d), p75: rd(pct(a, .75), d), p90: rd(pct(a, .9), d), mean: a.length ? rd(a.reduce((s, x) => s + x, 0) / a.length, d) : null });
const sum = (a) => a.reduce((s, x) => s + x, 0);
const KINDS = ['read', 'search', 'shell', 'test', 'build', 'web', 'helper', 'other'];
const kk = (k) => KINDS.includes(k) ? k : 'other';
const fam = (h) => { const m = (h.meta?.model || h.msgs[0]?.[2] || '').toLowerCase(); return /haiku/.test(m) ? 'haiku' : /sonnet/.test(m) ? 'sonnet' : /opus/.test(m) ? 'opus' : /fable/.test(m) ? 'fable' : 'other'; };
function owner(msgs, t) { let lo = 0, hi = msgs.length - 1, r = -1; while (lo <= hi) { const mid = (lo + hi) >> 1; if (msgs[mid][0] <= t) { r = mid; lo = mid + 1; } else hi = mid - 1; } return r; }

// anatomy of [t0, fw) for one thread
function anatomy(h, t0, fw) {
  const msgs = [...h.msgs].sort((a, b) => a[0] - b[0]); const rmap = new Map(h.res.map(r => [r[1], r[0]]));
  const uses = h.uses.filter(u => u[0] < fw && u[0] >= t0);
  const iv = uses.map(u => { const e = rmap.get(u[1]); return { s: u[0], e: Math.min(fw, e !== undefined && e > u[0] ? e : u[0]), k: kk(u[3]) }; });
  const pts = new Set([t0, fw]); for (const m of msgs) if (m[0] > t0 && m[0] < fw) pts.add(m[0]); for (const v of iv) { if (v.s > t0 && v.s < fw) pts.add(v.s); if (v.e > t0 && v.e < fw) pts.add(v.e); }
  const P = [...pts].sort((a, b) => a - b); const tool = Object.fromEntries(KINDS.map(k => [k, 0])); let model = 0; const perTurn = new Map(); let gaps = 0;
  for (let i = 0; i + 1 < P.length; i++) {
    const a = P[i], b = P[i + 1], d = b - a; if (d > GAP) { gaps += d; continue; }
    const fl = iv.filter(v => v.s <= a && v.e >= b && v.e > v.s);
    if (fl.length) for (const v of fl) tool[v.k] += d / fl.length / 1e3;
    else { model += d / 1e3; const o = owner(msgs, b); perTurn.set(o, (perTurn.get(o) || 0) + d / 1e3); }
  }
  const turnsIdx = []; for (let i = 0; i < msgs.length; i++) if (msgs[i][0] >= t0 && msgs[i][0] <= fw) turnsIdx.push(i);
  const callsPer = new Map(); for (const u of uses) { const o = owner(msgs, u[0]); callsPer.set(o, (callsPer.get(o) || 0) + 1); }
  const wi = owner(msgs, fw);
  return { tool, model, gaps: gaps / 1e3, turns: turnsIdx.map(i => ({ i, model: perTurn.get(i) || 0, out: msgs[i][6], ctx: ctxOf(msgs[i]), calls: callsPer.get(i) || 0, writing: i === wi })), calls: uses.length };
}

const rows = []; const latency = []; let plenMax = 0; let withP = 0;
for (const h of T) {
  if (!h.agent) continue; const s = span(h); if (!s) continue; const fw = firstWriteT(h); if (fw === null) continue;
  const A = anatomy(h, s[0], fw); const t = (fw - s[0]) / 1e3;
  const ev = events(h); const act = active(ev); const actPre = active(events(h, -Infinity, fw + 1), s[0]);
  const wset = new Set(h.uses.filter(u => u[3] === 'edit').map(u => norm(u[4][0], h.cwd)).filter(Boolean));
  const kinds = Object.fromEntries(KINDS.map(k => [k, 0])); for (const u of h.uses) if (u[0] < fw) kinds[kk(u[3])]++;
  const p = h.spawn?.[5]?.p; if (typeof p === 'string') { withP++; plenMax = Math.max(plenMax, p.length); }
  const lat = h.spawn ? (s[0] - h.spawn[0]) / 1e3 : null; if (lat !== null) latency.push(lat);
  rows.push({ t, A, kinds, calls: A.calls, plen: h.spawn?.[5]?.plen ?? null, p: typeof p === 'string' ? p : null, fam: fam(h), act, actPre, files: wset.size, actAfter: Math.max(0, act - actPre) });
}
const n = rows.length; const col = (f) => rows.map(f);
const shareOf = (x, tot) => tot > 0 ? x / tot : 0;
const totT = sum(col(r => r.t));
// 2
const toolTot = rows.map(r => sum(Object.values(r.A.tool)));
const phase = {
  seconds: S(col(r => r.t)), toolSeconds: S(toolTot), modelSeconds: S(col(r => r.A.model)), gapSkippedSeconds: S(col(r => r.A.gaps)),
  toolShareOfPhase: S(rows.map((r, i) => shareOf(toolTot[i], r.t)), 3), modelShareOfPhase: S(rows.map(r => shareOf(r.A.model, r.t)), 3),
  pooledShare: { tool: rd(sum(toolTot) / totT, 3), model: rd(sum(col(r => r.A.model)) / totT, 3) },
  toolByKind: Object.fromEntries(KINDS.map(k => [k, { seconds: S(col(r => r.A.tool[k])), pooledShareOfPhase: rd(sum(col(r => r.A.tool[k])) / totT, 3) }]))
};
// 3 and 4
const allTurns = rows.flatMap(r => r.A.turns); const earlier = allTurns.filter(t => !t.writing); const writing = allTurns.filter(t => t.writing);
const turnFig = (ts) => ({ n: ts.length, modelSeconds: S(ts.map(t => t.model)), outTokens: S(ts.map(t => t.out), 0), contextTokens: S(ts.map(t => t.ctx), 0), callsPerTurn: S(ts.map(t => t.calls)) });
const steps = {
  callsBeforeFirstWrite: S(col(r => r.calls)), callsByKind: Object.fromEntries(KINDS.map(k => [k, { perHelper: S(col(r => r.kinds[k])), pooledShare: rd(sum(col(r => r.kinds[k])) / sum(col(r => r.calls)), 3) }])),
  turnsBeforeFirstWrite_includingWritingTurn: S(col(r => r.A.turns.length)), allTurns: turnFig(allTurns),
  shareOfTurnsWithSeveralCalls: rd(allTurns.filter(t => t.calls > 1).length / allTurns.length, 3), shareOfTurnsWithNoCall: rd(allTurns.filter(t => t.calls === 0).length / allTurns.length, 3),
  helpersWithAnyParallelTurn: rd(rows.filter(r => r.A.turns.some(t => t.calls > 1)).length / n, 3)
};
const wvs = { earlierTurns: turnFig(earlier), writingTurn: turnFig(writing), writingTurnModelShareOfPhase: S(rows.map(r => shareOf(r.A.turns.find(t => t.writing)?.model || 0, r.t)), 3), helpersWhoseFirstWriteIsTurn1: rd(rows.filter(r => r.A.turns.length === 1).length / n, 3) };
// 5
const life = { activeSecondsWhole: S(col(r => r.act)), activeSecondsAfterFirstWrite: S(col(r => r.actAfter)), filesWritten: S(col(r => r.files), 0), preWriteShareOfActive: S(rows.filter(r => r.act > 0).map(r => r.actPre / r.act), 3), pooledPreWriteShare: rd(sum(col(r => r.actPre)) / sum(col(r => r.act)), 3) };
// 6a
const noHelperJobs = jobs.filter(j => !j.main.uses.some(u => u[3] === 'helper'));
const L = [];
for (const j of noHelperJobs) { const ev = events(j.main, j.t0, j.t1); if (!ev.length) continue; const fw = firstWriteT(j.main, j.t0, j.t1); if (fw === null) continue;
  const sub = { msgs: j.main.msgs.filter(m => m[0] >= j.t0 && m[0] < j.t1), uses: j.main.uses, res: j.main.res };
  const A = anatomy(sub, ev[0], fw); L.push({ t: (fw - ev[0]) / 1e3, fromHuman: (fw - j.t0) / 1e3, calls: A.calls, turns: A.turns.length, model: A.model, tool: sum(Object.values(A.tool)) }); }
const lead = { jobsInMainsThatNeverStartedAHelper: noHelperJobs.length, withAWrite: L.length, firstEventToFirstWriteSeconds: S(L.map(x => x.t)), humanMessageToFirstWriteSeconds: S(L.map(x => x.fromHuman)), calls: S(L.map(x => x.calls)), turns: S(L.map(x => x.turns)), modelSeconds: S(L.map(x => x.model)), toolSeconds: S(L.map(x => x.tool)) };
// 6b
const nextFile = { main: [], helper: [] }; let skipped = 0;
for (const th of T) {
  const E = th.uses.filter(u => u[3] === 'edit').sort((a, b) => a[0] - b[0]); if (E.length < 2) continue; const seen = new Set(); const msgs = [...th.msgs].sort((a, b) => a[0] - b[0]);
  let prev = null;
  for (const u of E) {
    const f = norm(u[4][0], th.cwd); const isNew = f && !seen.has(f); if (f) seen.add(f);
    if (prev !== null && isNew && seen.size >= 2) {
      if (th.humans.some(x => x > prev && x < u[0])) skipped++;
      else { const ev = events(th, prev, u[0] + 1); nextFile[th.agent ? 'helper' : 'main'].push({ s: active(ev, prev), calls: th.uses.filter(x => x[0] > prev && x[0] < u[0]).length, turns: new Set(msgs.filter(m => m[0] > prev && m[0] <= u[0]).map(m => m[1])).size }); }
    }
    prev = u[0];
  }
}
const nf = (a) => ({ pairs: a.length, activeSeconds: S(a.map(x => x.s)), calls: S(a.map(x => x.calls)), turns: S(a.map(x => x.turns)) });
const next = { main: nf(nextFile.main), helper: nf(nextFile.helper), pairsSkippedForHumanMessageBetween: skipped };
// 7
const bucket = (v, bs) => bs.find(b => v >= b[0] && v <= b[1])?.[2];
const splitBy = (f) => { const m = new Map(); for (const r of rows) { const k = f(r); if (k === undefined || k === null) continue; if (!m.has(k)) m.set(k, []); m.get(k).push(r); } return Object.fromEntries([...m].map(([k, rs]) => [k, { n: rs.length, shareOfHelpers: rd(rs.length / n, 3), seconds: S(rs.map(r => r.t)), modelSeconds: S(rs.map(r => r.A.model)), calls: S(rs.map(r => r.calls)) }])); };
const PATH = /([A-Za-z]:[\\/]|\b[\w.-]+[\\/][\w.-]+[\\/]?[\w.-]*\.(mjs|js|ts|md|json|rs|py|html|txt|jsx|tsx|css|toml|yml|yaml)\b)/;
const splits = {
  byModel: splitBy(r => r.fam), byBriefChars: splitBy(r => r.plen === null ? 'unknown' : r.plen < 1000 ? '<1K' : r.plen < 3000 ? '1-3K' : r.plen < 6000 ? '3-6K' : '6K+'),
  byCallsBeforeFirstWrite: splitBy(r => bucket(r.calls, [[0, 0, '0'], [1, 3, '1-3'], [4, 8, '4-8'], [9, 20, '9-20'], [21, 1e9, 'over 20']])),
  byBriefNamesAPath_prefixOnly: splitBy(r => r.p === null ? null : PATH.test(r.p) ? 'path in held prefix' : 'no path in held prefix')
};
const summary = { n, spawnLatencySeconds: S(latency), phase, steps, writingTurnVsEarlier: wvs, restOfLife: life, leadMainNoHelper: lead, nextNewFile: next, splits, cacheHoldsPromptPrefix: { helpersWithPrefix: withP, maxPrefixChars: plenMax } };
out('count13-start-anatomy', { summary });

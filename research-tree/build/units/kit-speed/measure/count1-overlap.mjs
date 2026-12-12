// Count 1 (D63, the redo risk): helpers of one job that ran at the same time; the share of pairs whose write set meets
// the other's read or write set. Read set = Read calls (exact files); "with search" adds a written file lying under a
// folder the other searched (Grep, Glob); "run = read all" counts a helper that ran code as reading the whole tree (D63's
// rule). Shell writes are not seen: pairs where either helper ran a writing shell command are counted apart.
import { loadThreads, buildJobs, writes, reads, searches, span, SIZE, CLASSES, jobActive, stats, out } from './lib.mjs';
const T = loadThreads(); const J = buildJobs(T);
const CODE = /\.(m?js|cjs|tsx?|jsx|py|rs|go|java|kt|cs|swift|rb|php|c|cc|cpp|h|hpp|sql|sh|ps1)$/;
const under = (f, dirs) => dirs.some(d => f === d || f.startsWith(d + '/'));
const rows = [];
for (const j of J) {
  const info = j.helpers.filter(h => span(h)).map(h => ({ s: span(h), w: new Set(writes(h)), r: new Set(reads(h)), g: [...new Set(searches(h))], shw: h.uses.some(u => u[5]?.shw), runs: h.uses.some(u => u[5]?.runs) }));
  if (info.length < 2) continue;
  let pairs = 0, meetF = 0, meetS = 0, meetRun = 0, ww = 0, code = 0, unseen = 0;
  for (let a = 0; a < info.length; a++) for (let b = a + 1; b < info.length; b++) {
    const A = info[a], B = info[b]; if (Math.min(A.s[1], B.s[1]) <= Math.max(A.s[0], B.s[0])) continue;
    pairs++;
    const hit = (X, Y) => [...X.w].filter(f => Y.w.has(f) || Y.r.has(f)); const hf = [...hit(A, B), ...hit(B, A)];
    const hs = hf.length ? hf : [...[...A.w].filter(f => under(f, B.g)), ...[...B.w].filter(f => under(f, A.g))];
    if (hf.length) meetF++; if (hs.length) meetS++; if (hs.length || (A.w.size && B.runs) || (B.w.size && A.runs)) meetRun++;
    if ([...A.w].some(f => B.w.has(f))) ww++; if (hf.some(f => CODE.test(f))) code++; if (A.shw || B.shw) unseen++;
  }
  if (pairs) rows.push({ proj: j.proj, sess: j.sess.slice(0, 8), cls: SIZE(jobActive(j)), helpers: info.length, pairs, meetF, meetS, meetRun, ww, code, unseen });
}
const sum = (k, rs) => rs.reduce((a, r) => a + r[k], 0); const sh = (k, rs) => +(sum(k, rs) / Math.max(1, sum('pairs', rs))).toFixed(3);
const by = (rs) => ({ jobs: rs.length, pairs: sum('pairs', rs), meetFiles: sh('meetF', rs), meetWithSearch: sh('meetS', rs), meetRunReadsAll: sh('meetRun', rs), writeWrite: sh('ww', rs), meetOnCode: sh('code', rs), shellWriteUnseen: sh('unseen', rs), perJobShareMeetFiles: stats(rs.map(r => r.meetF / r.pairs)) });
out('count1-overlap', { summary: { all: by(rows), ...Object.fromEntries(CLASSES.map(c => [c, by(rows.filter(r => r.cls === c))])) }, rows });

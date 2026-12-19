// Count 2b (the size of a redo against the part's first run; the one figure D67 and check-speed's RHO rest on).
// Kit speed revision, 1 December 2026. From held transcripts only (the cache extract.mjs writes), no run, no model.
// A redo pair: a helper h and the first later helper g of the same job that started after h's last event and either
// was given the same task (description equal, case and spaces aside) or edited a file h edited. Per pair:
//   whole = g's active time / h's active time            (a fresh redo, its start included)
//   after = g's active time after its first write / h's   (the redo without re-reading: the analogue of check-speed's
//                                                          RHO, a redo by the session that already holds the part)
//   and both weighted by the share of g's written files that h had written (g may do other work too).
// A re-edit by the job's lead (main thread) of a file h wrote, after h ended: the lead's edit calls on those files
// against h's own edit calls on them (a size proxy; the lead's time on them is not separable from its other work).
import { loadThreads, buildJobs, span, SIZE, jobActive, out, norm, threadActive, firstWriteT, med, p90, r1 } from './lib.mjs';
const T = loadThreads(); const J = buildJobs(T);
const edits = (th, t0 = -Infinity, t1 = Infinity) => th.uses.filter(u => u[3] === 'edit' && u[0] >= t0 && u[0] < t1).map(u => ({ t: u[0], f: norm(u[4][0], th.cwd) })).filter(e => e.f);
const pairs = [], lead = [];
for (const j of J) {
  const cls = SIZE(jobActive(j));
  const hs = j.helpers.filter(h => span(h)).sort((a, b) => span(a)[0] - span(b)[0]);
  const wr = new Map(hs.map(h => [h, new Set(edits(h).map(e => e.f))]));
  hs.forEach((h, i) => {
    const files = wr.get(h), end = span(h)[1], dx = String(h.meta?.description || '').trim().toLowerCase();
    const Th = threadActive(h); if (!(Th > 0)) return;
    for (const g of hs.slice(i + 1)) {
      if (span(g)[0] < end) continue;
      const sameTask = dx.length > 3 && String(g.meta?.description || '').trim().toLowerCase() === dx;
      const gf = wr.get(g), shared = [...files].filter(f => gf.has(f));
      if (!sameTask && !shared.length) continue;
      const Tg = threadActive(g), fw = firstWriteT(g), toFw = fw ? threadActive(g, -Infinity, fw) : Tg, after = Math.max(0, Tg - toFw);
      const share = gf.size ? shared.length / gf.size : 1;
      pairs.push({ proj: j.proj, cls, kind: sameTask ? 'same task' : 'same file', Th: r1(Th), Tg: r1(Tg), toFw: r1(toFw), whole: Tg / Th, after: after / Th, wholeShared: Tg * share / Th, afterShared: after * share / Th });
      break;
    }
    if (!files.size) return;
    const mine = edits(h).length, again = edits(j.main, end, j.t1).filter(e => files.has(e.f)).length;
    if (again) lead.push({ proj: j.proj, cls, helperEdits: mine, leadEdits: again, ratio: again / Math.max(1, mine) });
  });
}
const mean = (a) => (a.length ? a.reduce((x, y) => x + y, 0) / a.length : null);
const st = (a) => ({ n: a.length, mean: a.length ? +mean(a).toFixed(3) : null, med: a.length ? +med(a).toFixed(3) : null, p90: a.length ? +p90(a).toFixed(3) : null });
const sum = (ps) => Object.fromEntries(['whole', 'after', 'wholeShared', 'afterShared'].map(k => [k, st(ps.map(p => p[k]))]));
const summary = { pairs: { all: sum(pairs), sameTask: sum(pairs.filter(p => p.kind === 'same task')), sameFile: sum(pairs.filter(p => p.kind === 'same file')), ...Object.fromEntries(['small', '40-minute', '4-hour'].map(c => [c, sum(pairs.filter(p => p.cls === c))])) }, leadReedits: st(lead.map(l => l.ratio)) };
out('count2b-redo-size', { summary, pairs, lead });
console.log(JSON.stringify(summary, null, 1));

// Count 2 (redo, the largest risk): files a helper wrote that another thread of the same job edited again later; helpers
// whose work was redone or thrown away: a later helper of the job given the same task (same description once retry words
// are removed) or writing a file this helper wrote; helpers that did not complete (notice status, or an error result).
import { loadThreads, buildJobs, span, SIZE, CLASSES, jobActive, out, notifMap, norm } from './lib.mjs';
const T = loadThreads(); const J = buildJobs(T); const NM = notifMap(T);
const nd = (d) => String(d || '').toLowerCase().replace(/\b(retry|again|redo|re-?run|second|fix|repair|continue[sd]?|resume[sd]?|v\d+|round \d+|part \d+|\d+)\b/g, '').replace(/[^a-z]+/g, ' ').trim();
const rows = [];
for (const j of J) {
  if (!j.helpers.length) continue;
  const edits = []; for (const th of [j.main, ...j.helpers]) for (const u of th.uses) if (u[3] === 'edit' && u[0] >= j.t0 && u[0] < j.t1) edits.push({ t: u[0], th, f: norm(u[4][0], th.cwd) });
  const hs = j.helpers.filter(h => span(h)).sort((a, b) => span(a)[0] - span(b)[0]);
  const r = { proj: j.proj, cls: SIZE(jobActive(j)), helpers: hs.length, filesWritten: 0, filesReedited: 0, reedited: 0, sameTask: 0, sameTaskExact: 0, sameFile: 0, notCompleted: 0, any: 0, anyStrict: 0, writers: 0 };
  hs.forEach((h, i) => {
    const mine = edits.filter(e => e.th === h); const files = [...new Set(mine.map(e => e.f))]; if (files.length) r.writers++;
    let re = 0; for (const f of files) { r.filesWritten++; const last = Math.max(...mine.filter(e => e.f === f).map(e => e.t)); if (edits.some(e => e.th !== h && e.f === f && e.t > last)) { r.filesReedited++; re++; } }
    const d = nd(h.meta?.description); const later = hs.slice(i + 1);
    const st = d.length > 3 && later.some(g => nd(g.meta?.description) === d);
    const sf = files.length > 0 && later.some(g => edits.some(e => e.th === g && files.includes(e.f)));
    const n = NM.get(h.meta?.toolUseId); const pr = h.parent?.res.find(x => x[1] === h.meta?.toolUseId);
    const nc = (n && n[2] && n[2] !== 'completed') || (pr && pr[2] === 1);
    const dx = String(h.meta?.description || '').trim().toLowerCase(); const stx = dx.length > 3 && later.some(g => String(g.meta?.description || '').trim().toLowerCase() === dx);
    if (re) r.reedited++; if (st) r.sameTask++; if (stx) r.sameTaskExact++; if (sf) r.sameFile++; if (nc) r.notCompleted++; if (re || st || sf || nc) r.any++; if (re || stx || sf || nc) r.anyStrict++;
  });
  rows.push(r);
}
const S = (k, rs) => rs.reduce((a, r) => a + r[k], 0);
const by = (rs) => ({ jobs: rs.length, helpers: S('helpers', rs), writingHelpers: S('writers', rs), shareFilesReeditedByAnotherThread: +(S('filesReedited', rs) / Math.max(1, S('filesWritten', rs))).toFixed(3),
  perHelper: Object.fromEntries(['reedited', 'sameTask', 'sameTaskExact', 'sameFile', 'notCompleted', 'any', 'anyStrict'].map(k => [k, +(S(k, rs) / Math.max(1, S('helpers', rs))).toFixed(3)])),
  shareJobsWithAnyRedo: +(rs.filter(r => r.any).length / Math.max(1, rs.length)).toFixed(3), shareJobsWithAnyRedoStrict: +(rs.filter(r => r.anyStrict).length / Math.max(1, rs.length)).toFixed(3) });
out('count2-redo', { summary: { all: by(rows), ...Object.fromEntries(CLASSES.map(c => [c, by(rows.filter(r => r.cls === c))])) }, rows });

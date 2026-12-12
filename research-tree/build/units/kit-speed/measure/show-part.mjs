// Prints, for one helper (by description), its lead's reads before the spawn, the helper's reads and writes, and its
// prompt length. Used to set up the fork-start run. Kit speed measurements, 1 December 2026.
import { loadThreads, buildJobs, reads, writes, searches, tok } from './lib.mjs';
const want = process.argv.slice(2); const T = loadThreads(); buildJobs(T);
for (const h of T.filter(t => t.agent && want.some(w => (t.meta?.description || '') === w))) {
  const m = h.parent, s = h.spawn; const jt0 = Math.max(...m.humans.filter(x => x <= s[0]));
  const lr = [...new Set(reads(m, jt0, s[0]))], ls = [...new Set(searches(m, jt0, s[0]))];
  const leadTok = m.msgs.filter(x => x[0] >= jt0 && x[0] < s[0]).reduce((a, x) => a + tok(x), 0);
  console.log(`== ${h.meta.description} | agent ${h.agent} sess ${h.sess} cwd ${h.cwd} | spawn ${new Date(s[0]).toISOString()} | plen ${s[5].plen} type ${s[5].type} model ${s[5].model}`);
  console.log(`lead front: ${Math.round((s[0] - jt0) / 1e3)} s, ${(leadTok / 1e6).toFixed(2)} M, reads ${lr.length}: ${lr.map(x => x.split('/').slice(-3).join('/')).join(', ')}`);
  console.log(`helper reads: ${[...new Set(reads(h))].map(x => x.split('/').slice(-3).join('/')).join(', ')}`);
  console.log(`helper writes: ${[...new Set(writes(h))].join(', ')}; calls ${h.uses.length}; tokens ${(h.msgs.reduce((a, x) => a + tok(x), 0) / 1e6).toFixed(2)} M`);
}

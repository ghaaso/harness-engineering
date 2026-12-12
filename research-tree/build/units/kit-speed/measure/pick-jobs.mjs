// Candidate list jobs of this repository for the fork-start run: a lead that gave 3 or more parts to helpers, each part
// writing one to three files. Kit speed measurements, 1 December 2026.
import { loadThreads, buildJobs, writes, tok, norm } from './lib.mjs';
const T = loadThreads(); const J = buildJobs(T).filter(j => j.proj === 'C--Users-User-Documents-projects-harness-engineering');
const rows = [];
for (const j of J) {
  const parts = j.helpers.filter(h => h.parent === j.main).map(h => { const w = [...new Set(writes(h))]; const fw = h.uses.find(u => u[3] === 'edit'); const t0 = h.msgs[0]?.[0] ?? h.uses[0]?.[0];
    const tk = h.msgs.reduce((a, m) => a + tok(m), 0); return { a: h.agent, d: h.meta?.description, m: h.meta?.model, w, tk, fw: fw ? Math.round((fw[0] - t0) / 1e3) : null, n: h.msgs.length }; });
  const good = parts.filter(p => p.w.length >= 1 && p.w.length <= 3 && p.tk < 2.5e6 && /sonnet/i.test(p.m || ''));
  if (good.length >= 3) rows.push({ sess: j.sess.slice(0, 8), t0: new Date(j.t0).toISOString().slice(0, 16), parts: good.length, all: parts.length, ex: good.slice(0, 6).map(p => `${p.d} | ${p.w.map(x => x.split('/').slice(-2).join('/')).join(',')} | ${(p.tk / 1e6).toFixed(2)}M fw${p.fw}s n${p.n}`) });
}
for (const r of rows) { console.log(`${r.sess} ${r.t0} parts ${r.parts}/${r.all}`); for (const e of r.ex) console.log('   ' + e); }

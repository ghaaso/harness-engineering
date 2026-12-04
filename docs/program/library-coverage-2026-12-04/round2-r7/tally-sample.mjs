// tally-sample.mjs: the blind sample's share of conclusions the library holds (round 2, R7, 2026-12-04).
//   node docs/program/library-coverage-2026-12-04/round2-r7/tally-sample.mjs <match.jsonl> [--before <match.jsonl>]
// Reads SAMPLE-conclusions.jsonl and a matcher's answers. An answer "held" or "partly" counts only when at least one
// id it gives is a current record of the journal on disk (exists, not named in another record's supersedes); an
// answer whose ids all fail counts as "not". Prints per document and in all: held, partly, not; the share held and the
// share held or partly. With --before, the same for an earlier answer file and the change.
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
const here = dirname(fileURLToPath(import.meta.url));
const top = join(here, '..', '..', '..', '..');
const jl = (p) => readFileSync(p, 'utf8').split(/\r?\n/).filter((l) => l.trim()).map((l) => { try { return JSON.parse(l); } catch { return null; } }).filter(Boolean);
const recs = [];
const jdir = join(top, 'library', 'journal');
for (const d of readdirSync(jdir)) { const p = join(jdir, d); if (!statSync(p).isDirectory()) continue; for (const f of readdirSync(p)) if (f.endsWith('.jsonl')) recs.push(...jl(join(p, f))); }
const sup = new Set(recs.flatMap((r) => (Array.isArray(r.supersedes) ? r.supersedes : r.supersedes ? [r.supersedes] : [])));
const cur = new Set(recs.filter((r) => !sup.has(r.id)).map((r) => r.id));
const concl = jl(join(here, 'SAMPLE-conclusions.jsonl'));
function tally(file) {
  const ans = new Map(jl(file).map((a) => [`${a.doc}#${a.n}`, a]));
  const per = new Map(); let bad = 0, missing = 0;
  for (const c of concl) {
    const a = ans.get(`${c.doc}#${c.n}`);
    let h = a ? a.held : 'not';
    if (!a) missing++;
    if (h === 'held' || h === 'partly') { const ok = (a.ids || []).some((i) => cur.has(i)); if (!ok) { h = 'not'; bad++; } }
    const e = per.get(c.doc) || { held: 0, partly: 0, not: 0 }; e[h === 'held' || h === 'partly' ? h : 'not']++; per.set(c.doc, e);
  }
  const all = { held: 0, partly: 0, not: 0 }; for (const e of per.values()) for (const k in all) all[k] += e[k];
  return { per, all, bad, missing, n: concl.length };
}
const pct = (a, b) => (b ? Math.round((1000 * a) / b) / 10 : 0);
const show = (label, t) => {
  console.log(`${label}: ${t.n} conclusions; held ${t.all.held} (${pct(t.all.held, t.n)} %), partly ${t.all.partly}, not ${t.all.not}; held or partly ${pct(t.all.held + t.all.partly, t.n)} %` +
    `${t.bad ? `; ${t.bad} answers with no current id counted as not` : ''}${t.missing ? `; ${t.missing} unanswered counted as not` : ''}`);
  for (const [d, e] of t.per) console.log(`  ${e.held}/${e.partly}/${e.not}  ${d}`);
};
const argv = process.argv.slice(2);
const b = argv.indexOf('--before');
if (b >= 0) show('before', tally(argv[b + 1]));
show(b >= 0 ? 'after' : 'answers', tally(argv[0]));

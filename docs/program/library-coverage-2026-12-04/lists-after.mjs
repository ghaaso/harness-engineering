// lists-after.mjs: the audit's lists for L08 and L09 (library/AUDIT-2026-12-04.md), regenerated over the journal as it
// stands (library fix session F, 2026-12-04). Read-only on the journal; writes two files beside this one.
//   node docs/program/library-coverage-2026-12-04/lists-after.mjs [--print]
// L09 (unmarked-replacements-after.txt): the audit's 21 (unmarked-replacements.txt), and every current session record
// dated 2026-11-21 or later whose claim the journal tool's own warning flags (tools/journal-rules.mjs REPLACES_RE, no
// "supersedes", not an open "proposed correction of"), leaving out the records written to settle the audit.
// L08 (rulings-holding-results-after.txt): the audit's 27 (rulings-holding-results.txt).
// An entry is settled when a record carrying the search word "audit L09" (or "audit L08") names it in `see`: for L09 an
// adjudication that supersedes the replaced record or says why none is superseded; for L08 a fact or result holding
// what the ruling built or measured, or an adjudication saying why there is none. Unsettled entries print as OPEN.
import { readFileSync, writeFileSync } from 'node:fs';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readJournal, currentOf } from '../../../tools/board.mjs';
import { REPLACES_RE } from '../../../tools/journal-rules.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..', '..', '..');
const j = readJournal(root);
const byId = new Map(j.records.map((r) => [r.id, r]));
const current = new Set(currentOf(j.records).map((r) => r.id));
const idsOf = (file) => readFileSync(join(here, file), 'utf8').split(/\r?\n/).map((l) => /^([a-z][a-z0-9]*-\d{4,})\b/.exec(l)).filter(Boolean).map((m) => m[1]);
const tagged = (tag) => j.records.filter((r) => Array.isArray(r.o.handles) && r.o.handles.includes(tag));
const short = (s, n = 150) => (s.length > n ? s.slice(0, n - 3) + '...' : s);

function settle(ids, tag) {
  const answers = tagged(tag);
  return ids.map((id) => {
    const by = answers.filter((a) => (a.o.see || []).includes(id));
    const r = byId.get(id);
    const state = !r ? 'NOT IN THE JOURNAL' : current.has(id) ? 'current' : 'superseded';
    if (!by.length) return { id, open: true, line: `${id} | ${state} | OPEN | ${r ? short(r.o.claim) : ''}` };
    return { id, open: false, line: `${id} | ${state} | settled by ${by.map((a) => `${a.id} (${a.o.kind}${a.o.supersedes ? ', supersedes ' + a.o.supersedes.join(' ') : ''})`).join('; ')}: ${short(by[0].o.claim, 220)}` };
  });
}

// L09
const audit21 = idsOf('unmarked-replacements.txt');
const answer = new Set([...tagged('audit L09'), ...tagged('audit L08')].map((r) => r.id));
const flagged = currentOf(j.records).filter((r) => !/^x\d+$/.test(r.prefix) && String(r.o.date) >= '2026-11-21' && !answer.has(r.id)
  && typeof r.o.claim === 'string' && REPLACES_RE.test(r.o.claim) && !(Array.isArray(r.o.supersedes) && r.o.supersedes.length)
  && !(r.o.kind === 'open' && /^\s*proposed correction of\b/i.test(r.o.claim))).map((r) => r.id);
const extra = flagged.filter((id) => !audit21.includes(id));
const l09 = settle(audit21, 'audit L09');
// Beyond the audit's list: shown so the top session can judge them; session F's task was the 21, so these are labelled,
// not counted as open entries of the audit's list.
const l09x = settle(extra, 'audit L09').map((x) => (x.open ? { ...x, line: x.line.replace(' | OPEN | ', ' | not adjudicated (outside the audit\'s 21; the top session\'s to judge) | ') } : x));
const l08 = settle(idsOf('rulings-holding-results.txt'), 'audit L08');
const head = (t, xs) => `# ${t}: ${xs.length} entries, ${xs.filter((x) => x.open).length} open (regenerated ${new Date().toISOString().slice(0, 10)} by lists-after.mjs)`;
const out09 = [head('L09, the audit\'s 21 replacements', l09), ...l09.map((x) => x.line), '',
  `# L09, further current records since 2026-11-21 that the journal tool's warning flags, outside the audit's list: ${l09x.length} (${l09x.filter((x) => x.open).length} not adjudicated)`, ...l09x.map((x) => x.line)].join('\n') + '\n';
const out08 = [head('L08, the audit\'s 27 rulings holding results or no quote', l08), ...l08.map((x) => x.line)].join('\n') + '\n';
if (process.argv.includes('--print')) { process.stdout.write(out09 + '\n' + out08); process.exit(0); }
writeFileSync(join(here, 'unmarked-replacements-after.txt'), out09);
writeFileSync(join(here, 'rulings-holding-results-after.txt'), out08);
console.log(`L09: ${l09.filter((x) => x.open).length} of ${l09.length} open; further flagged outside the audit's list: ${l09x.length} (${l09x.filter((x) => x.open).length} not adjudicated). L08: ${l08.filter((x) => x.open).length} of ${l08.length} open.`);

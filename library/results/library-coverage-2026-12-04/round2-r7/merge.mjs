// merge.mjs: the readers' checked records, one input per prefix (round 2, R7, 2026-12-04).
//   node docs/program/library-coverage-2026-12-04/round2-r7/merge.mjs        writes ld<n>.jsonl here and prints counts
// Takes R-<name>.checked.jsonl (the records that passed check-numbers.mjs); a status the README does not list is mapped:
// "summary" (a figure the document compiles from another document) -> "reasoned" with a note; a record holding the
// owner's own words in "quote" gets status "owner".
import { readFileSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
const here = dirname(fileURLToPath(import.meta.url));
const MAP = { ld1: ['diagram'], ld2: ['improve'], ld3: ['kit-alg'], ld4: ['kit-design', 'kit-speed-d'], ld5: ['monitor-old'], ld6: ['old-build'], ld7: ['refute-a', 'refute-b'], ld8: ['top9'] };
const status = new Map(); const kinds = new Map(); let total = 0, mapped = 0, owner = 0;
for (const [p, names] of Object.entries(MAP)) {
  const out = [];
  for (const n of names) {
    for (const l of readFileSync(join(here, `R-${n}.checked.jsonl`), 'utf8').split(/\r?\n/).filter((x) => x.trim())) {
      const r = JSON.parse(l);
      if (r.status === 'summary') mapped++; // kept: the README's status for a figure read only as a summary
      if (r.quote && /owner|his words|he (said|wrote|ruled)/i.test(r.claim) && r.status !== 'owner') { r.status = 'owner'; owner++; }
      status.set(r.status, (status.get(r.status) || 0) + 1); kinds.set(r.kind, (kinds.get(r.kind) || 0) + 1);
      out.push(JSON.stringify(r));
    }
  }
  writeFileSync(join(here, `${p}.jsonl`), out.join('\n') + '\n');
  total += out.length; console.log(p, out.length);
}
console.log('total', total, 'summary->reasoned', mapped, 'owner', owner);
console.log('kinds', JSON.stringify(Object.fromEntries(kinds)), 'status', JSON.stringify(Object.fromEntries(status)));

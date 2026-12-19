// Assemble the hypothesis from the designer's sections and the parts' decision blocks, carried word for word.
// Usage: node research-tree/build/units/kit-design/integ/assemble.mjs   (then tools/check-hypothesis.mjs and check-design.mjs)
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
const HERE = dirname(fileURLToPath(import.meta.url)), UNIT = resolve(HERE, '..'), ROOT = resolve(UNIT, '../../../..');
const OUT = join(ROOT, 'docs/program/hypotheses/KIT-SYSTEM-HYPOTHESIS-2026-12-01.md');
const rd = (p) => readFileSync(p, 'utf8').replace(/\r\n/g, '\n');
// From the first decision heading (### D.. or ### M..) to the next "## " heading or the DONE line.
function blocks(file) {
  const L = rd(join(UNIT, file)).split('\n');
  const i = L.findIndex((l) => /^### [DM]\d+\./.test(l));
  if (i < 0) throw new Error(`no decision blocks in ${file}`);
  let j = i + 1;
  while (j < L.length && !/^## /.test(L[j]) && !/^(DONE|STOPPED)/.test(L[j])) j++;
  return L.slice(i, j).join('\n').trim();
}
function section(file, word) {
  const L = rd(join(UNIT, file)).split('\n');
  const i = L.findIndex((l) => /^## /.test(l) && l.includes(word));
  if (i < 0) return '';
  let j = i + 1;
  while (j < L.length && !/^## /.test(L[j]) && !/^(DONE|STOPPED)/.test(L[j])) j++;
  return L.slice(i + 1, j).join('\n').trim();
}
const parts = [
  ['P1-ACCOUNT-SPLIT.md', '## 2. Part 1: the account, the split rule, the time model (designers P1 and P1b)'],
  ['P2-PROTOCOL.md', '## 3. Part 2: the commit protocol, the check as a parameter, the machine (designers P2, P2b and P2c)'],
  ['P3-CODE-FACTS.md', '## 4. Part 3: facts read from the code (designer P3)'],
  ['P4-MODEL.md', '## 5. Part 4: the trained model as an adviser (designer P4)'],
];
let text = rd(join(HERE, 'A-head.md')).trim() + '\n';
for (const [f, h] of parts) {
  text += `\n${h}\n\nCarried word for word from \`research-tree/build/units/kit-design/${f}\`; its section "Hands to the others" gives the interfaces.\n\n${blocks(f)}\n`;
  if (f === 'P4-MODEL.md') text += `\nP4's candidates (from its section "Candidates"):\n\n${section(f, 'Candidates')}\n`;
}
const faults = existsSync(join(HERE, 'C-faults.md')) ? rd(join(HERE, 'C-faults.md')).trim() : '## No return of the old faults\n\n(not yet written)';
text += '\n' + rd(join(HERE, 'B-tail.md')).trim().replace('<!--FAULTS-->', faults) + '\n';
writeFileSync(OUT, text);
process.stdout.write(`wrote ${OUT} (${text.length} bytes)\n`);

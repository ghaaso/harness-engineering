// The acceptance check of the kit system design (brief research-tree/build/briefs/KIT-DESIGN.md, section 7).
// Usage: node research-tree/build/units/kit-design/check-design.mjs [hypothesis file]
// Exit 0 only if: the form check of the hypothesis gate passes; every R id has a filled row under "## Requirements
// met"; every S and X id has a filled row under "## No return of the old faults"; part P2's checker runs, exits 0, and
// prints "PASS Xnn" for every X row whose "shown by" cell names the checker; the reading ledger names all ten sources
// and both learning files. Reads only, and runs the checker.
import { readFileSync, existsSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, '../../../..');
const FILE = process.argv[2] || join(ROOT, 'docs/program/hypotheses/KIT-SYSTEM-HYPOTHESIS-2026-12-01.md');
const CHECKER = join(HERE, 'machine/check-machine.mjs');
const faults = [];
const say = (ok, what) => { process.stdout.write(`${ok ? 'ok  ' : 'FAIL'} ${what}\n`); if (!ok) faults.push(what); };

const text = existsSync(FILE) ? readFileSync(FILE, 'utf8') : '';
say(!!text, `hypothesis file readable: ${FILE}`);

// 1. The form check of the hypothesis gate.
globalThis.HYPOTHESIS_GATE_IMPORT = true;
const { checkHypothesis } = await import(new URL('file:///' + join(ROOT, '.claude/hooks/hypothesis-gate.mjs').replace(/\\/g, '/')).href);
const form = text ? checkHypothesis(text, ROOT) : ['no text'];
say(!form.length, `form check (tools/check-hypothesis.mjs)${form.length ? ': ' + form.join(' | ') : ''}`);

// A "## " section by a word of its heading.
function section(word) {
  const lines = text.split(/\r?\n/);
  const i = lines.findIndex((l) => /^## /.test(l) && l.toLowerCase().includes(word.toLowerCase()));
  if (i < 0) return null;
  let j = i + 1;
  while (j < lines.length && !/^## /.test(lines[j])) j++;
  return lines.slice(i + 1, j);
}
// Rows of a table in a section, keyed by the first cell.
function rows(sec) {
  const m = new Map();
  for (const l of sec || []) {
    if (!/^\|/.test(l)) continue;
    const cells = l.split('|').slice(1, -1).map((c) => c.trim());
    if (cells.length < 2) continue;
    m.set(cells[0].replace(/\*/g, ''), cells.slice(1));
  }
  return m;
}
const filled = (cells) => !!cells && cells.length >= 2 && cells.every((c) => c && !/^(-|–|tbd|todo|\?)$/i.test(c));

// 2. Requirements met: R1 to R12.
const req = rows(section('Requirements met'));
say(!!section('Requirements met'), 'section "## Requirements met" present');
for (let k = 1; k <= 12; k++) say(filled(req.get(`R${k}`)), `requirement R${k} has a filled row`);

// 3. No return of the old faults: S1 to S7 and X01 to X24; checker lines for the rows that name it.
const old = rows(section('No return of the old faults'));
say(!!section('No return of the old faults'), 'section "## No return of the old faults" present');
const ids = [...Array(7)].map((_, i) => `S${i + 1}`).concat([...Array(24)].map((_, i) => `X${String(i + 1).padStart(2, '0')}`));
for (const id of ids) say(filled(old.get(id)), `${id} has a filled row`);
const byChecker = ids.filter((id) => (old.get(id) || []).some((c) => /checker/i.test(c) && !/not showable/i.test(c)));

// 4. P2's checker.
let out = '';
if (existsSync(CHECKER)) {
  const r = spawnSync(process.execPath, [CHECKER], { cwd: dirname(CHECKER), encoding: 'utf8', timeout: 230000 });
  out = (r.stdout || '') + (r.stderr || '');
  say(r.status === 0, `checker exits 0 (status ${r.status}); last line: ${out.trim().split(/\r?\n/).pop()}`);
} else say(false, `checker present: ${CHECKER}`);
for (const id of byChecker) say(new RegExp(`^PASS ${id}\\b`, 'm').test(out), `checker prints PASS ${id}`);
say(!/^FAIL /m.test(out), 'checker prints no FAIL line');

// 5. The reading ledger.
const ledger = (section('Reading ledger') || []).join('\n');
say(!!ledger, 'section "## Reading ledger" present');
for (const s of ['01-greedy', '02-approx', '03-online', '04-sgall', '05-graham', '06-schwiegelshohn', '07-heartbeat',
  '08-bhg', '09-zuul', '10-luby', 'MECHANISMS-NEURAL.md', 'MECHANISMS-DATA.md'])
  say(ledger.includes(s), `ledger names ${s}`);

process.stdout.write(faults.length ? `FAILED: ${faults.length} faults\n` : `ALL OK: ${byChecker.length} X/S rows shown by the checker\n`);
process.exit(faults.length ? 1 : 0);

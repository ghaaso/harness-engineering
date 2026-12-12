// dev loop: node tools/runworks.mjs <workdir> [--mutants] <id...>  runs works-check bodies on a work copy (host node), and with --mutants
// also on a copy with the check's changed version (must fail).
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { pathToFileURL } from 'node:url';
import { fileURLToPath } from 'node:url';
import { suite } from '../checks/_lib/run.mjs';
import * as work from '../checks/_lib/work.mjs';
import { WORKS } from './works.mjs';
import { WORKS2 } from './works2.mjs';
const ALL = { ...WORKS, ...WORKS2 };
const args = process.argv.slice(2);
const dir = args.shift();
const withMut = args[0] === '--mutants' && args.shift();
let bad = 0;
async function run(id, wd) {
  const t = suite();
  const M = work.loadLib(wd);
  await ALL[id].body({ work: wd }, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
}
for (const id of args) {
  if (!ALL[id]) { console.log(id, 'NO SUCH CHECK'); bad++; continue; }
  let r;
  try { r = await run(id, dir); } catch (e) { r = { pass: false, detail: 'threw ' + e.message }; }
  console.log((r.pass ? 'PASS ' : 'FAIL ') + id + (r.pass ? '' : ' ' + r.detail.slice(0, 600)));
  if (!r.pass) bad++;
  if (withMut) {
    const m = ALL[id].mutant;
    const copy = fs.mkdtempSync(path.join(os.tmpdir(), 'mut-'));
    fs.cpSync(dir, copy, { recursive: true, filter: (s) => !s.split(path.sep).includes('.git') });
    const text = fs.readFileSync(path.join(copy, m.file), 'utf8');
    const n = text.split(m.from).length - 1;
    if (n !== 1) { console.log('   MUTANT does not apply: "' + m.from.slice(0, 60) + '" occurs ' + n + 'x in ' + m.file); bad++; continue; }
    fs.writeFileSync(path.join(copy, m.file), text.replace(m.from, () => m.to));
    const fails = [];
    for (const other of args.filter((x) => x.split('.')[0] === id.split('.')[0])) {
      let mr;
      try { mr = await run(other, copy); } catch (e) { mr = { pass: false, detail: 'threw ' + e.message }; }
      if (!mr.pass) fails.push(other + ': ' + mr.detail.slice(0, 110));
    }
    const only = fails.length === 1 && fails[0].startsWith(id + ':');
    console.log('   mutant ' + (only ? 'fails only itself: ' + fails[0].slice(id.length + 2, id.length + 90) : 'PROBLEM, failing: ' + fails.join(' | ')));
    if (!only) bad++;
    fs.rmSync(copy, { recursive: true, force: true });
  }
}
process.exit(bad ? 1 : 0);

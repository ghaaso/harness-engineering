// The plan reader's oracle, part 2: runs the approved drawing's extractor (extract2.mjs and structure.mjs, copied from
// C:/planview-poc/v2/ and brought to the checks' reading of a plan, pv-plan.mjs planOfTranscript, by unit
// l2-fix-planview-content) on fixture/ at a fixed "now", and writes expected.json (its data.json).
// Only three lines are changed, in a generated copy: the transcripts folder, "now", and where the result goes.
//   node run-oracle.mjs
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';

const HERE = path.dirname(new URL(import.meta.url).pathname).replace(/^\/([A-Za-z]:)/, '$1');
export const NOW = 4102444800000; // 2100-01-01: past every fixture file's change time, so no session counts as running
let t = fs.readFileSync(path.join(HERE, 'extract2.mjs'), 'utf8');
const rep = (a, b) => { if (!t.includes(a)) throw new Error('missing: ' + a); t = t.replace(a, b) };
rep("const ROOT = 'C:/Users/User/.claude/projects/C--Users-User-Documents-projects-harness-engineering';", `const ROOT = ${JSON.stringify(path.join(HERE, 'fixture'))};`);
rep('const now = Date.now();', `const now = ${NOW};`);
rep("fs.writeFileSync(path.join(OUT, 'data.json'), JSON.stringify(data, null, 1));", "fs.writeFileSync(path.join(OUT, 'expected.json'), JSON.stringify(data, null, 1));");
rep("fs.writeFileSync(path.join(OUT, 'data.js'), 'window.DATA=' + JSON.stringify(data) + ';');", '');
const gen = path.join(HERE, 'extract2.gen.mjs');
fs.writeFileSync(gen, t);
try { execFileSync(process.execPath, [gen], { stdio: ['ignore', 'ignore', 'inherit'] }) } finally { fs.rmSync(gen) }
console.log('expected.json written');

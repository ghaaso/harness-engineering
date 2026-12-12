// count-job.mjs: the counted places of a job, between two commits of a local git repository.
// Written for this folder from the one-job step of the packet count (kit-sandbox scripts/v2/formula/c2/count.mjs, `one`):
// the same programs, in the same order, with the command line and the paths made arguments.
//   usage: node count-job.mjs <repo folder> <base commit> <end commit> [--out <file>] [--lang ts|py] [--id <job id>]
// What it does: the diff base..end (git diff -p -U0 -M), the places of that change (lib/git.mjs computeChange), the state
// of the project at base and at end (v2/run.mjs stateOf: the indexer, the facts of every file, the rules), the record of
// the change (v2/rules.mjs recordOf: places, links) and the readings of it (v2/measures.mjs measure).
// It prints the counted places outside tests, code places, files and lines, and writes the record as one line of a
// .jsonl file (the file that count-authors.mjs in ../formula reads). It runs no model. It needs: node 18 or later, git,
// and the packages named in README.md (typescript; scip-typescript or scip-python) in COUNT_NODE_MODULES.
import fs from 'node:fs'; import path from 'node:path';

const EMPTY = '4b825dc642cb6eb9a060e54bf8d69288fbf21569';
const a = process.argv.slice(2);
const flag = (k) => { const i = a.indexOf(k); return i >= 0 ? a[i + 1] : null; };
const pos = a.filter((x, i) => !x.startsWith('--') && !(i > 0 && a[i - 1].startsWith('--')));
if (pos.length < 3 || a.includes('--help')) {
  console.log(`usage: node count-job.mjs <repo folder> <base commit> <end commit> [--out <file>] [--lang ts|py] [--id <job id>]
  Counts the places of the change base..end in a local git repository: places outside tests, code places, files, lines.
  Writes the record (one line) to --out (default ./count-<job id>.jsonl) and prints the figures.
  Reads: the repository (git), the packages in COUNT_NODE_MODULES (default ./node_modules beside this file).
  Languages read: TypeScript and JavaScript (.ts .tsx .mts .cts .js .jsx .mjs .cjs) or Python (.py .pyi), one of the two
  for a run; configuration files (.json .yml .yaml .toml .ini .cfg) are counted as places that are not code. Other
  languages (Go, Rust, Java, ...) are not read: see README.md.
  Work folder for the checked-out states: COUNT_WORK (default: a folder in the system temporary folder), removed at the end.`);
  process.exit(0);
}
// loaded only now, so that the usage prints on a machine that has not yet got the packages
const { git, parseLog, computeChange } = await import('./lib/git.mjs');
const { fileClass } = await import('./lib/places.mjs');
const { stateOf, freeGB, cleanWork } = await import('./v2/run.mjs');
const { recordOf, buildState } = await import('./v2/rules.mjs');
const { measure } = await import('./v2/measures.mjs');
const [repo, base, end] = pos;
const id = flag('--id') || ('job-' + end.slice(0, 8));
const out = path.resolve(flag('--out') || `count-${id}.jsonl`);
const sh = (r) => git(repo, ['rev-parse', r]).trim();
const baseSha = base === 'EMPTY' ? null : sh(base), endSha = sh(end);

// the language: the one with more changed files (the indexer takes one language a run)
let lang = flag('--lang');
const names = git(repo, ['diff', '--name-only', '-M', baseSha || EMPTY, endSha]).split('\n').filter(Boolean);
const n = { ts: 0, py: 0 }; for (const f of names) { const c = fileClass(f); if (c === 'ts' || c === 'py') n[c]++; }
if (!lang) lang = n.ts >= n.py ? 'ts' : 'py';
if (!n.ts && !n.py) { console.log('no TypeScript, JavaScript or Python file changed between the two commits: nothing this count can read.'); process.exit(2); }
if (n.ts && n.py) console.log(`note: both TypeScript/JavaScript (${n.ts} files) and Python (${n.py} files) changed; counting ${lang} only.`);
if (freeGB(path.dirname(out)) < 4) { console.log('stop: under 4 GB free'); process.exit(3); }

const t0 = Date.now();
const d = git(repo, ['diff', '-p', '-U0', '-M', '--no-color', baseSha || EMPTY, endSha]);
const c = parseLog('\x01COMMIT\x00' + endSha + '\x00' + (baseSha || '') + '\x00\x00' + id + '\n' + d)[0]; c.parent = baseSha;
const ch = computeChange(repo, c);
const oldS = baseSha ? stateOf(repo, baseSha, lang) : null;
const newS = stateOf(repo, endSha, lang, { prior: oldS });
const record = recordOf({ sha: endSha, name: id, date: '', subject: id, places: ch.places, oldState: oldS ? oldS.state : buildState({}), newState: newS.state });
record.jobId = id;
const optimistic = measure(record, 'optimistic'), safe = measure(record, 'safe');
const outside = record.nodes.filter((x) => !x.test), code = outside.filter((x) => !x.conf);
const files = new Set(outside.map((x) => x.file)).size, lines = outside.reduce((s, x) => s + (x.add || 0), 0);
fs.mkdirSync(path.dirname(out), { recursive: true }); fs.writeFileSync(out, JSON.stringify(record) + '\n');
console.log(`job ${id}: ${baseSha ? baseSha.slice(0, 8) : 'empty'}..${endSha.slice(0, 8)}, language ${lang}`);
console.log(`places in all:            ${record.nodes.length}`);
console.log(`places outside tests:     ${outside.length}   <- the counted places n of the formula`);
console.log(`  of them code places:    ${code.length}   (configuration places: ${outside.length - code.length})`);
console.log(`files outside tests:      ${files}`);
console.log(`added lines outside tests: ${lines}`);
console.log(`links in the record:      ${record.links.length}; code places seen by the readings: optimistic ${optimistic.nCode}, safe ${safe.nCode}`);
console.log(`errors reading files: ${ch.errors}; files too large to read: ${ch.bigSkipped}; indexer failed: ${(oldS && oldS.stats.indexFailed) || newS.stats.indexFailed ? 'YES (' + ((oldS && oldS.stats.indexError) || newS.stats.indexError) + ')' : 'no'}`);
console.log(`record written to ${out} (${((Date.now() - t0) / 1000).toFixed(0)} s)`);
console.log('next: node ../formula/count-authors.mjs --record <that file> --job ' + id + ' --out <folder>');
cleanWork();
var DONE
DONE

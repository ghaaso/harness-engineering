// c5-jobs.mjs: writes places/c5-jobs.json for the eight Black jobs of C5.  usage: node tools/c5-jobs.mjs
// n, n_s: the count's places and the places outside the given tests (work/SELECTION.md of the first packet, the table of the 70 candidates).
// The request text is made as the first packet's gen-jobs.mjs makes REQUEST.md: every commit message of base..end, the test command, the given test files.
import fs from 'node:fs'; import path from 'node:path'; import { execFileSync } from 'node:child_process';
const HERE = path.resolve(import.meta.dirname, '..'); const KS = 'C:/Users/User/Documents/projects/kit-sandbox/'; const CBK = 'C:/Users/User/Documents/projects/kit-sandbox-codebases/black';
const SEL = 'C:/Users/User/Documents/projects/harness-engineering/research-tree/build/units/formula-paper/c2-packet/work/SELECTION.md';
const git = (args) => execFileSync('git', ['-c', 'core.quotepath=off', '-C', CBK, ...args], { encoding: 'utf8', maxBuffer: 2 ** 31 - 1 });
const EMPTY = '4b825dc642cb6eb9a060e54bf8d69288fbf21569';
const ids = ['black-pr08', 'black-pr07', 'black-pr04', 'black-pr06', 'black-pr10', 'black-pr11', 'black-pr01', 'black-w2-4'];
const table = new Map(); for (const l of fs.readFileSync(SEL, 'utf8').split('\n')) { const c = l.split('|').map((x) => x.trim()); if (c.length > 8 && /^black-/.test(c[1]) && /^\d+$/.test(c[5])) table.set(c[1], { n: +c[5], nS: +c[6].replace(/\D.*/, '') }); }
const facts = JSON.parse(fs.readFileSync(KS + 'runs2/formula/c2/facts.json', 'utf8')); const large = JSON.parse(fs.readFileSync(KS + 'runs2/formula/large/selection-black.json', 'utf8')).jobs;
const TEST = { 'black-pr08': 'python tests/test_black.py', 'black-pr04': 'python tests/test_black.py', 'black-w2-4': 'python tests/test_black.py', 'black-pr01': 'PYTHONPATH=src python -m pytest tests --run-optional no_python2' };
const FIX = [/(^|\/)__snapshots__\//, /\.snap$/, /(^|\/)(tests?|test)\/(data|fixtures?)\//, /(^|\/)(fixtures?|testdata|test-data)\//];
const isTest = (p) => /(^|\/)(__tests__|tests?|spec|runtime[-_]tests)\//.test(p) || /(^|\/)test_[^/]*\.py$/.test(p) || /\.(test|spec)\.[cm]?[jt]sx?$/.test(p) || /(^|\/)conftest\.py$/.test(p);
const c2apply = JSON.parse(fs.readFileSync(KS + 'runs2/formula/c2/apply.json', 'utf8')).jobs;
const out = [];
for (const id of ids) {
  let base, end; if (facts[id]) { base = facts[id].base; end = facts[id].end; } else { const j = large.find((x) => x.id === id); base = j.parent || EMPTY; end = j.sha; }
  const given = git(['diff', '--name-status', '--no-renames', base, end]).split('\n').filter(Boolean).map((l) => l.split('\t')).filter(([s, p]) => s !== 'D' && (isTest(p) || FIX.some((r) => r.test(p)))).map(([, p]) => p);
  const test = TEST[id] || 'PYTHONPATH=src python -m pytest tests --run-optional no_jupyter';
  const msgs = git(['log', '--reverse', '--format=%s%n%n%b', base === EMPTY ? end : `${base}..${end}`]).replace(/\r/g, '').replace(/\n{3,}/g, '\n\n').trimEnd();
  const request = `Make the change described below in this repository.\n\nThe tests that judge it are already in the working tree (listed at the end); do not change them. The change is\nfinished when this command passes:\n\n    ${test}\n\nWork on your own until it passes: do not ask questions, and decide for yourself wherever the description is silent.\nWork from this repository alone: do not fetch this project's own code or history from the network.\n\nWhat the change is, in its authors' own words (the commit messages, oldest first):\n\n${msgs}\n\nThe test files that judge it:\n\n${given.join('\n')}\n`;
  let t = table.get(id); if (!t) throw new Error('no row for ' + id);
  const ap = c2apply.find((x) => x.id === id); if (ap && ap.nAll !== undefined) t = { n: ap.nAll, nS: ap.nS }; // chosen jobs: the count's own figures (a union counted whole, not the sum of its windows)
  out.push({ id, base: base === EMPTY ? null : base, end, n: t.n, n_s: t.nS, test_command: test, given_tests: given, fetch: ['git clone https://github.com/psf/black.git', base === EMPTY ? 'git checkout ' + end : 'git checkout ' + base], plan_law_seconds: +(17.1 * Math.pow(t.n, 0.55)).toFixed(1), request });
}
fs.writeFileSync(path.join(HERE, 'places/c5-jobs.json'), JSON.stringify({ law: 'seconds = 17.1 * n^0.55', jobs: out }, null, 1));
console.log(out.map((j) => `${j.id} n ${j.n} n_s ${j.n_s} plan ${j.plan_law_seconds} s, ${j.given_tests.length} given, request ${j.request.length} chars`).join('\n'));

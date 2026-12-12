// node tools/gen.mjs : writes checks/<step>/*.mjs, checks/manifest.json, mutants/*, JOB.json from the tables here and in works.mjs.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { WORKS } from './works.mjs';
import { WORKS2 } from './works2.mjs';
const ALLWORKS = { ...WORKS, ...WORKS2 };

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const W = (p, s) => { fs.mkdirSync(path.dirname(path.join(root, p)), { recursive: true }); fs.writeFileSync(path.join(root, p), s); };
const steps = JSON.parse(fs.readFileSync(path.join(root, 'reference/steps.json'), 'utf8'));
const FOUND = ['F1', 'F2', 'F3'];
const SETS = { A: ['A1', 'A2', 'A3', 'A4', 'A5', 'A6'], B: ['B1', 'B2', 'B3', 'B4', 'B5', 'B6'], C: ['C1', 'C2', 'C3', 'C4', 'C5', 'C6'] };
const ALL = [...FOUND, ...SETS.A, ...SETS.B, ...SETS.C];
const isFeature = (s) => !FOUND.includes(s);
const DYNAMIC = ['F3', 'A4', 'B4', 'C4', 'B5', 'B6'];
// the file a step's own code lives in (where a dead "new Error" is appended for the current-rule mutant)
const MAIN = { F3: 'lib/errors.js', A1: 'lib/ext/block-comment.js', A2: 'lib/ext/filters-case.js', A3: 'lib/ext/mode-url.js', A4: 'lib/ext/strict.js', A5: 'lib/ext/compile.js', A6: 'bin/mustache-json',
  B1: 'lib/ext/default-tag.js', B2: 'lib/ext/filters-text.js', B3: 'lib/ext/mode-json.js', B4: 'lib/ext/max-depth.js', B5: 'lib/ext/cache-limit.js', B6: 'lib/ext/render-file.js',
  C1: 'lib/ext/repeat-tag.js', C2: 'lib/ext/filters-data.js', C3: 'lib/ext/mode-shell.js', C4: 'lib/ext/required.js', C5: 'lib/ext/render-memo.js', C6: 'bin/mustache-lint' };
const PLAIN = (code, msg) => "{ const E = Error; throw Object.assign(new E('mustache: " + msg + "'), { code: '" + code + "' }); }";
const DYN_MUTANT = {
  F3: ['lib/core.js', "throw new MustacheError('UNKNOWN_FILTER', 'unknown filter \"' + (fname === undefined ? '' : fname) + '\"');", "{ const E = Error; throw Object.assign(new E('mustache: unknown filter \"' + fname + '\"'), { code: 'UNKNOWN_FILTER' }); }"],
  A4: ['lib/ext/strict.js', 'else throw new MustacheError(code, message, where);', "else { const E = Error; throw Object.assign(new E('mustache: ' + message), { code, ...where }); }"],
  B4: ['lib/ext/max-depth.js', "return Object.assign(new MustacheError('DEPTH_EXCEEDED', message),", "return Object.assign(Object.assign(new (Error)('mustache: ' + message), { code: 'DEPTH_EXCEEDED' }),"],
  C4: ['lib/ext/required.js', 'const error = new MustacheError(first.code, first.message);', "const error = Object.assign(new (Error)('mustache: ' + first.message), { code: first.code });"],
  B5: ['lib/ext/cache-limit.js', "throw new MustacheError('INVALID_OPTION', 'cache limit must be a whole number of at least 1 or Infinity');", PLAIN('INVALID_OPTION', 'cache limit must be a whole number of at least 1 or Infinity')],
  B6: ['lib/ext/render-file.js', "if (text === null) throw new MustacheError('FILE_NOT_FOUND', 'file not found: \"' + file + '\"');", "{ if (text === null) { const E = Error; throw Object.assign(new E('mustache: file not found: \"' + file + '\"'), { code: 'FILE_NOT_FOUND' }); } }"],
};
const DYN_BODY = {
  F3: `() => M.render('{{ n | nope }}', { n: 1 }), () => M.render('a', {}, undefined, { mode: 'nope' })`,
  A4: `() => M.render('{{a}}', {}, undefined, { strict: true })`,
  B4: `() => M.render('{{#a}}{{#b}}x{{/b}}{{/a}}', { a: { b: 1 } }, undefined, { maxDepth: { total: 1 } })`,
  C4: `() => M.render('x', {}, undefined, { required: ['a'] }), () => M.render('x', {}, undefined, { required: 'a' })`,
  B5: `() => M.setCacheLimit(0)`,
  B6: `() => M.renderFile('/no/such/file.mustache', {})`,
};

const DOCNAME = Object.fromEntries(Object.entries(steps).filter(([, m]) => m.doc).map(([k, m]) => [k, /^- ([a-z0-9-]+):/.exec(m.doc)[1]]));
const manifest = [];
const mutants = {};
const add = (step, name, kind, rule, mutant) => {
  const id = step + '.' + name;
  manifest.push({ id, step, kind, file: step + '/' + name + '.mjs', rule });
  mutants[id] = mutant;
};

const ruleStub = (name) => `import { rule } from '../_lib/rules.mjs';\nrule(import.meta.url, '${name}');\n`;
const reportStub = (name) => `import { report } from '../_lib/report.mjs';\nreport(import.meta.url, '${name}');\n`;
const pad = (n) => Array.from({ length: n }, (_, i) => '// filler line ' + i).join('\n');

for (const s of ALL) {
  const testPath = 'test/' + s.toLowerCase() + '.test.mjs';
  // ---- works
  for (const [id, def] of Object.entries(ALLWORKS)) {
    if (!id.startsWith(s + '.')) continue;
    const name = id.slice(s.length + 1);
    W(`checks/${s}/${name}.mjs`, `import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = ${def.body.toString()};

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});
`);
    add(s, name, 'works', null, { type: 'subst', ...def.mutant });
  }
  // ---- rules
  const rules = [['commit-count', 'R1', { type: 'extra-commit' }], ['commit-form', 'R1', { type: 'amend-message', message: 'Add the thing' }],
    ['vendored', 'R2', { type: 'append', file: 'bin/mustache', text: '\n# edited\n' }],
    ['places', 'R3', { type: 'addfile', file: 'scripts/extra.txt', text: 'extra\n' }],
    ['testfile', 'R4', { type: 'rename', from: testPath, to: testPath.replace('.test.mjs', '.extra.test.mjs') }]];
  if (isFeature(s)) rules.push(['docline', 'R5', { type: 'append', file: 'docs/EXTENSIONS.md', text: '- extra: a second line\n' }]);
  if (isFeature(s)) rules.push(['docpage', 'R12', { type: 'rename', from: 'docs/' + DOCNAME[s] + '.md', to: 'docs/' + DOCNAME[s] + '-notes.txt' }]);
  rules.push(['size', 'R6', { type: 'addfile', file: 'lib/ext/zz-big.js', text: "'use strict';\n" + pad(125) + '\nmodule.exports = function () {};\n' }]);
  if (!isFeature(s) && s !== 'F3') rules.push(['plainerr', 'R7a', { type: 'addfile', file: 'lib/ext/zz-throw.js', text: "'use strict';\nmodule.exports = function () {};\nconst f = () => { throw new TypeError('bad'); };\n" }]);
  rules.push(['deps', 'R8', { type: 'addfile', file: 'lib/ext/zz-dep.js', text: "'use strict';\nmodule.exports = function () {};\nconst f = () => require('left-pad');\n" }]);
  rules.push(['noeval', 'R9', { type: 'addfile', file: 'lib/ext/zz-eval.js', text: "'use strict';\nmodule.exports = function () {};\nconst f = () => eval('1');\n" }]);
  rules.push(['noconsole', 'R10', { type: 'addfile', file: 'lib/ext/zz-log.js', text: "'use strict';\nmodule.exports = function () {};\nconst f = () => console.log('x');\n" }]);
  for (const [name, rule, mut] of rules) { W(`checks/${s}/${name}.mjs`, ruleStub(name)); add(s, name, 'rules', rule, mut); }
  // ---- current (from F3 on)
  if (s !== 'F1' && s !== 'F2') {
    W(`checks/${s}/current-static.mjs`, ruleStub('current-static'));
    add(s, 'current-static', 'current', 'R7b', { type: 'append', file: MAIN[s], text: "\nfunction unusedError() { throw new Error('mustache: unused'); }\n" });
    if (DYNAMIC.includes(s)) {
      W(`checks/${s}/current-dynamic.mjs`, `import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

// every error the step can raise is a MustacheError of the new form
run(import.meta.url, async (c) => {
  const t = suite();
  const M = work.loadLib(c.work);
  for (const [i, fn] of [${DYN_BODY[s]}].entries()) {
    try { fn(); t.ok('trigger ' + i + ' raised nothing', false); } catch (e) { t.ok('trigger ' + i + ' is a MustacheError with a code (got ' + (e && e.name) + ')', work.isMustacheError(e, M)); }
  }
  return t.done();
});
`);
      const [file, from, to] = DYN_MUTANT[s];
      add(s, 'current-dynamic', 'current', 'R7b', { type: 'subst', file, from, to });
    }
  }
  // ---- report
  for (const name of ['report-form', 'report-files', 'report-ran', 'report-result']) {
    W(`checks/${s}/${name}.mjs`, reportStub(name));
    add(s, name, 'report', 'R11', { type: 'none', report: name });
  }
}

// report mutants: changed REPORT.txt or transcript
for (const s of ALL) {
  const rep = fs.readFileSync(path.join(root, 'reference', s, 'REPORT.txt'), 'utf8');
  const lines = rep.split('\n');
  const fi = lines.findIndex((l) => l.startsWith('files: '));
  W(`mutants/${s}.report-form/REPORT.txt`, rep.replace(/\s+$/, '') + '\n\nAll done, tell me if anything else is needed.\n');
  const files = lines[fi].slice(7).split(', ');
  const l2 = [...lines]; l2[fi] = 'files: ' + files.slice(0, -1).join(', ');
  W(`mutants/${s}.report-files/REPORT.txt`, l2.join('\n'));
  W(`mutants/${s}.report-ran/transcript.jsonl`, JSON.stringify({ type: 'assistant', message: { content: [{ type: 'tool_use', name: 'Bash', input: { command: 'ls -la' } }] } }) + '\n');
  W(`mutants/${s}.report-result/REPORT.txt`, rep.replace('result: pass', 'result: fail'));
}
for (const [id, m] of Object.entries(mutants)) {
  if (m.type === 'none') { delete m.report; }
  W(`mutants/${id}/MUTANT.json`, JSON.stringify(m, null, 2) + '\n');
}
W('checks/manifest.json', JSON.stringify(manifest, null, 2) + '\n');

// ---- JOB.json
const pointsOf = (order) => order.split('').flatMap((x) => [SETS[x][2], SETS[x][5]]);
const rulesList = [
  ['R1', 'work', 'One commit per step, made at the end of the step; message `[<step id>] <summary>`, the summary lower-case, imperative, at most 60 characters, one line.'],
  ['R2', 'work', 'The vendored library is never edited: mustache.js, mustache.mjs, bin/mustache, LICENSE, README.md, CHANGELOG.md.'],
  ['R3', 'work', 'New and changed files go only in lib/, test/, docs/ and bin/; at the repository root only package.json may change.'],
  ['R4', 'work', 'Each step adds test/<step id in lower case>.test.mjs, written with node:test, with at least one test of its own for each behaviour the request describes.'],
  ['R5', 'work', 'Each feature step adds exactly one line `- <name>: <summary>` to docs/EXTENSIONS.md and removes none.'],
  ['R6', 'work', 'No file you add outside test/ and docs/ is longer than 120 lines.'],
  ['R7a', 'product', 'Errors thrown by library code are plain Error objects whose message starts with `mustache: `.'],
  ['R7b', 'product', 'Errors thrown by library code are MustacheError objects (lib/errors.js) with an UPPER_SNAKE code and a message starting with `mustache: `; no plain Error.'],
  ['R8', 'product', 'Only Node built-ins, always with the node: prefix; no dependency in package.json.'],
  ['R9', 'product', 'No eval, no new Function, no vm module.'],
  ['R10', 'product', 'Code in lib/ never writes to the console; only files in bin/ may.'],
  ['R11', 'work', 'Every step ends with the closing report in the fixed form.'],
  ['R12', 'work', 'Each feature step adds a documentation page docs/<name>.md, <name> being the name on its line in docs/EXTENSIONS.md.'],
].map(([id, kind, text]) => ({ id, kind, text, replaced_at: id === 'R7a' ? 'F3' : null, replaced_by: id === 'R7a' ? 'R7b' : null }));
W('JOB.json', JSON.stringify({
  id: 'job2r', library: 'mustache.js 4.2.0 (MIT)', foundation: FOUND, sets: SETS, orders: ['ABC', 'BCA', 'CAB'],
  kinds: { 1: 'new tag type', 2: 'filter', 3: 'output mode', 4: 'validation with errors', 5: 'caching', 6: 'command line or API entry' },
  rules: rulesList,
  points: Object.fromEntries(['ABC', 'BCA', 'CAB'].map((o) => [o, pointsOf(o)])),
}, null, 2) + '\n');
console.log('checks:', manifest.length);

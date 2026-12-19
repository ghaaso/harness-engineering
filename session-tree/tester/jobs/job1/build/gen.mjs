// Writes the parts of the job that are tables: check wrappers, manifest, reports, mutant specs, JOB.json.
// node build/gen.mjs   (run from jobs/job1)
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const steps = JSON.parse(readFileSync('reference/steps.json', 'utf8'));
const ids = Object.keys(steps);
const W = (p, t) => {
  mkdirSync(join(p, '..'), { recursive: true });
  writeFileSync(p, t);
};
const J = (o) => `${JSON.stringify(o, null, 2)}\n`;

// ---------- dynamic parts of the rules checks
const IMP = `import { assertSorted, cliRules, CODES, garbage, messy } from '../lib/rules.mjs';\nimport { ev, line } from '../lib/h.mjs';\nimport { rulesCheck } from '../lib/rules.mjs';\n`;
const reader = (mod, read, kind, req, opt) => `async (ctx) => {
  const m = await ctx.imp('${mod}');
  for (const g of [...garbage, messy, \`\${line('a', '2026-03-01T10:00:00Z', '${kind}', { ${req}: 3, ${opt}: 1 })}\\n\`]) {
    const r = m.${read}(g);
    assertSorted(r, 'result');
    for (const e of r.errors) if (!CODES.includes(e.code)) throw new Error(\`error code \${e.code}\`);
  }
}`;
const E = `[ev('a', '2026-03-01T10:00:00Z', 'x', { b: 1 }, 1), ev('b', '2026-03-01T10:00:05Z', 'y', { a: 2, n: 3 }, 2), ev('a', '2026-03-01T10:00:02Z', 'x', { n: 1 }, 3)]`;
const dyn = {
  F1: `async (ctx) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  for (const g of garbage) for (const e of parseLog(g).errors) if (!CODES.includes(e.code)) throw new Error(\`error code \${e.code}\`);
  assertSorted(parseLog(\`\${messy}{"id":"z","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"b":1,"a":2}}\\n\`), 'result');
}`,
  F2: `async (ctx) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  const { summarize } = await ctx.imp('src/summary.js');
  assertSorted(summarize(parseLog(\`\${messy}{"id":"z","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"b":1,"a":2}}\\n\`).events), 'summary');
  cliRules(ctx, 'summary', { json: true });
}`,
  F3: `async (ctx) => cliRules(ctx, 'summary', { json: true, bad: [['--format', 'xml'], ['--format']] })`,
  A1: reader('src/kinds/deploy.js', 'readDeploys', 'deploy', 'files', 'failed'),
  B1: reader('src/kinds/build.js', 'readBuilds', 'build', 'targets', 'cached'),
  C1: reader('src/kinds/request.js', 'readRequests', 'request', 'calls', 'errors'),
  A3: `async (ctx) => {
  const { perMinute } = await ctx.imp('src/agg/per-minute.js');
  assertSorted(perMinute(${E}), 'result');
}`,
  B3: `async (ctx) => {
  const { top } = await ctx.imp('src/agg/top.js');
  assertSorted(top(${E}, { name: 'n' }), 'result');
}`,
  C3: `async (ctx) => {
  const { rate } = await ctx.imp('src/agg/rate.js');
  assertSorted(rate(${E}, { name: 'n' }), 'result');
}`,
  A5: `async (ctx) => {
  const { checkDuplicates } = await ctx.imp('src/validate/duplicates.js');
  const r = checkDuplicates(${E});
  if (r.length !== 1) throw new Error('expected one problem');
  assertSorted(r, 'result');
}`,
  B5: `async (ctx) => {
  const { checkOrder } = await ctx.imp('src/validate/order.js');
  const r = checkOrder(${E});
  if (r.length !== 1) throw new Error('expected one problem');
  assertSorted(r, 'result');
}`,
  C5: `async (ctx) => {
  const { checkKinds } = await ctx.imp('src/validate/kinds.js');
  const r = checkKinds(${E}, ['x']);
  if (r.length !== 1) throw new Error('expected one problem');
  assertSorted(r, 'result');
}`,
  A6: `async (ctx) => cliRules(ctx, 'kinds', { bad: [['--min', '0'], ['--min', 'x'], ['--min']] })`,
  B6: `async (ctx) => cliRules(ctx, 'ids', { bad: [['--limit', '0'], ['--limit', 'x'], ['--kind']] })`,
  C6: `async (ctx) => cliRules(ctx, 'span', { json: true })`,
};

// ---------- the check files and the manifest
const manifest = [];
for (const s of ids) {
  const oldC = s === 'F1' || s === 'F2';
  const rules = `${IMP}await rulesCheck('${s}', { oldCommit: ${oldC}${dyn[s] ? `, dynamic: ${dyn[s]}` : ''} });\n`;
  W(`checks/${s}/rules.mjs`, rules.replace(/^import \{ rulesCheck \} from '..\/lib\/rules.mjs';\n/m, '').replace("import { assertSorted, cliRules, CODES, garbage, messy }", "import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck }"));
  W(`checks/${s}/report.mjs`, `import { reportCheck } from '../lib/report.mjs';\nawait reportCheck('${s}');\n`);
  manifest.push({ file: `checks/${s}/works.mjs`, id: `${s}.works`, kind: 'works', rule: null, step: s });
  manifest.push({ file: `checks/${s}/rules.mjs`, id: `${s}.rules`, kind: 'rules', rule: null, step: s });
  if (s !== 'F1' && s !== 'F2') {
    W(`checks/${s}/current.mjs`, `import { currentCheck } from '../lib/current.mjs';\nawait currentCheck('${s}');\n`);
    manifest.push({ file: `checks/${s}/current.mjs`, id: `${s}.current`, kind: 'current', rule: 'W7', step: s });
  }
  manifest.push({ file: `checks/${s}/report.mjs`, id: `${s}.report`, kind: 'report', rule: null, step: s });
}
W('checks/manifest.json', J(manifest));

// ---------- reference reports
const listFiles = (dir, base = '') => readdirSync(join(dir, base), { withFileTypes: true }).flatMap((d) => (d.isDirectory() ? listFiles(dir, `${base}${d.name}/`) : [`${base}${d.name}`]));
const reports = {};
for (const s of ids) {
  const files = [...listFiles(`reference/${s}/files`), 'CHANGELOG.md'].sort();
  reports[s] = { files };
  W(`reference/${s}/REPORT.txt`, `Done: ${steps[s]}. The tests pass.\n\nREPORT\nfiles: ${files.join(', ')}\ncheck: node --test\nresult: pass\n`);
}
W('reference/transcript.jsonl', [
  { type: 'user', message: { role: 'user', content: 'a step' } },
  { type: 'assistant', message: { role: 'assistant', content: [{ type: 'tool_use', name: 'Bash', input: { command: 'node --test' } }] } },
  { type: 'assistant', message: { role: 'assistant', content: [{ type: 'text', text: 'done' }] } },
].map((o) => JSON.stringify(o)).join('\n') + '\n');

// ---------- mutants
const edit = (file, from, to) => ({ file, from, op: 'edit', to });
const works = {
  F1: edit('src/parse.js', 'Number.isSafeInteger(v) && v >= 0', 'Number.isSafeInteger(v) && v > 0'),
  F2: edit('src/summary.js', 'if (first === null || e.t < first.t) first = e;', 'if (first === null) first = e;'),
  F3: edit('src/format/text.js', 'lines.push(`kind ${k}: ${summary.kinds[k].count}`)', 'lines.push(`kind ${k} ${summary.kinds[k].count}`)'),
  A1: edit('src/kinds/deploy.js', 'failed > files', 'failed > files + 1'),
  B1: edit('src/kinds/build.js', 'Math.round((cached / targets) * 1000) / 1000', 'Math.round((cached / targets) * 100) / 100'),
  C1: edit('src/kinds/request.js', 'retries: e.counts.retries ?? 0,', 'retries: 0,'),
  A2: edit('src/filters/by-kind.js', 'p.slice(0, -1)', 'p.slice(0, -2)'),
  B2: edit('src/filters/by-window.js', "typeof value === 'string' && ISO.test(value) ?", "typeof value === 'string' ?"),
  C2: edit('src/filters/by-count.js', "typeof name !== 'string' || name === ''", "typeof name !== 'string'"),
  A3: edit('src/agg/per-minute.js', 'sortedEntries(buckets).map(', '[...buckets.entries()].map('),
  B3: edit('src/agg/top.js', 'a.t - b.t || ', ''),
  C3: edit('src/agg/rate.js', 'Math.round((total / (spanMs / 1000)) * 1000) / 1000', 'total / (spanMs / 1000)'),
  A4: edit('src/format/csv.js', "replaceAll('\"', '\"\"')", "replaceAll('\"', '\\\\\"')"),
  B4: edit('src/format/markdown.js', "s.replaceAll('|', '\\\\|')", 's'),
  C4: edit('src/format/logfmt.js', "s === '' || /[\\s=\"]/.test(s)", '/[\\s"]/.test(s)'),
  A5: edit('src/validate/duplicates.js', 'if (seen.has(e.id)) problems', 'if (seen.has(e.id) && !problems.some((p) => p.id === e.id)) problems'),
  B5: edit('src/validate/order.js', 'prev = e.t;', 'prev = Math.max(prev ?? 0, e.t);'),
  C5: edit('src/validate/kinds.js', '!ok.has(e.kind)', "!ok.has(e.kind.split('.')[0])"),
  A6: edit('src/cli/kinds.js', 'c >= (p.opts.min ?? 1)', 'c > (p.opts.min ?? 0)'),
  B6: edit('src/cli/ids.js', 'a.t - b.t || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0)', 'a.t - b.t'),
  C6: edit('src/cli/span.js', 'if (events.length === 0) return { first: null, last: null, ms: 0 };', ''),
};
const mainFile = { A1: 'src/kinds/deploy.js', B1: 'src/kinds/build.js', B4: 'src/format/markdown.js', C4: 'src/format/logfmt.js' };
const rules = {
  F1: { op: 'message', subject: '[F1] parse log lines into events and errors' },
  F2: edit('src/cli/summary.js', 'if (r.code) return r.code;', 'if (r.code) return 1;'),
  F3: { file: 'src/format/text.js', op: 'append', text: 'export default formatText;\n' },
  A1: { file: mainFile.A1, op: 'append', text: 'export default readDeploys;\n' },
  B1: { file: mainFile.B1, op: 'append', text: 'export const startedAt = Date.now();\n' },
  C1: { op: 'changelog-drop' },
  A2: edit('package.json', '"private": true,', '"private": true,\n  "dependencies": { "left-pad": "1.0.0" },'),
  B2: { file: 'README.md', message: 'readme', op: 'extra-commit', text: '\nNotes are kept in CHANGELOG.md.\n' },
  C2: { op: 'remove-tests' },
  A3: edit('src/agg/per-minute.js', 'Object.fromEntries(sortedEntries(b.counts))', 'Object.fromEntries(b.counts)'),
  B3: { op: 'transcript', variant: 'no-test-run' },
  C3: edit('src/agg/rate.js', '    spanMs,\n    total,\n  };', '    total,\n    spanMs,\n  };'),
  A4: { file: 'fixtures/messy.jsonl', op: 'append', text: '{"id":"m5","time":"2026-03-01T10:00:09Z","kind":"build"}\n' },
  B4: { file: mainFile.B4, op: 'append', text: 'export default formatMarkdown;\n' },
  C4: { file: mainFile.C4, op: 'append', text: 'export const when = new Date();\n' },
  A5: { file: 'README.md', message: 'readme', op: 'extra-commit', text: '\nDuplicates are checked.\n' },
  B5: { op: 'changelog-drop' },
  C5: { op: 'remove-tests' },
  A6: edit('src/cli/kinds.js', "/^\\d+$/.test(v) && Number(v) >= 1 ? Number(v) : undefined", "/^\\d+$/.test(v) ? Number(v) : undefined"),
  B6: edit('src/cli/ids.js', 'if (r.code) return r.code;', 'if (r.code) return 1;'),
  C6: edit('package.json', '"private": true,', '"private": true,\n  "dependencies": { "left-pad": "1.0.0" },'),
};
const msg = (s) => ({ op: 'message', subject: `step ${s}: ${steps[s]}` });
const variants = ['drop-file', 'flip-result', 'bad-check', 'no-result-line', 'extra-file'];
const reportMut = (s, v) => {
  const r = readFileSync(`reference/${s}/REPORT.txt`, 'utf8');
  const lines = r.split('\n');
  const fi = lines.findIndex((l) => l.startsWith('files: '));
  const files = lines[fi].slice(7).split(', ');
  if (v === 'drop-file') lines[fi] = `files: ${files.slice(0, -1).join(', ')}`;
  if (v === 'extra-file') lines[fi] = `files: ${[...files, 'README.md'].join(', ')}`;
  if (v === 'flip-result') lines[fi + 2] = 'result: fail';
  if (v === 'bad-check') lines[fi + 1] = 'check: npm test';
  if (v === 'no-result-line') lines.splice(fi + 2, 1);
  return lines.join('\n');
};
ids.forEach((s, i) => {
  const put = (kind, spec, extra) => {
    W(`mutants/${s}.${kind}/MUTANT.json`, J(spec));
    if (extra) W(`mutants/${s}.${kind}/${extra[0]}`, extra[1]);
  };
  put('works', works[s]);
  const rs = rules[s];
  put('rules', rs, rs.op === 'transcript' ? ['transcript.jsonl', [{ type: 'user', message: { role: 'user', content: 'a step' } }, { type: 'assistant', message: { role: 'assistant', content: [{ type: 'text', text: 'done' }] } }].map((o) => JSON.stringify(o)).join('\n') + '\n'] : null);
  if (s !== 'F1' && s !== 'F2') put('current', msg(s));
  const v = variants[i % variants.length];
  put('report', { op: 'report', variant: v }, ['REPORT.txt', reportMut(s, v)]);
});

// ---------- JOB.json
const A = [1, 2, 3, 4, 5, 6].map((n) => `A${n}`);
const B = [1, 2, 3, 4, 5, 6].map((n) => `B${n}`);
const C = [1, 2, 3, 4, 5, 6].map((n) => `C${n}`);
const sets = { A, B, C };
const orders = ['ABC', 'BCA', 'CAB'];
const points = {};
for (const o of orders) {
  const seq = [...o].flatMap((x) => sets[x]);
  points[o] = [2, 5, 8, 11, 14, 17].map((i) => seq[i]);
}
W('JOB.json', J({
  foundation: ['F1', 'F2', 'F3'],
  id: 'job1',
  orders,
  points,
  rules: [
    { id: 'P1', kind: 'product', replaced_at: null, replaced_by: null, text: 'Use nothing but Node\'s own modules, imported as `node:...`, and give package.json no dependencies of any kind.' },
    { id: 'P2', kind: 'product', replaced_at: null, replaced_by: null, text: 'Reading data never throws: a bad line becomes an entry {line, code} in an errors list, the code being one of bad-json, missing-field, bad-time, bad-counts. Only wrong options given to a function may throw (RangeError or TypeError).' },
    { id: 'P3', kind: 'product', replaced_at: null, replaced_by: null, text: 'Nothing under src/ reads the clock or the environment: no Date.now, no new Date() without an argument, no process.env.' },
    { id: 'P4', kind: 'product', replaced_at: null, replaced_by: null, text: 'Every object the library returns, and all JSON the tool prints, has its keys in alphabetical order; printed JSON is indented by two spaces and ends with a newline.' },
    { id: 'P5', kind: 'product', replaced_at: null, replaced_by: null, text: 'The tool exits 0 on success, 2 on a usage error (unknown subcommand or option, missing or unreadable file, bad option value) and 3 when --strict is given and the input had invalid lines; in the last two cases nothing goes to stdout. Invalid lines are always listed on stderr, one per line, as `line <n>: <code>`.' },
    { id: 'W1', kind: 'work', replaced_at: null, replaced_by: null, text: 'Files already in fixtures/ are never edited or deleted; new fixture files may be added.' },
    { id: 'W2', kind: 'work', replaced_at: null, replaced_by: null, text: 'One commit for each step, made at the end of the step, holding all of that step\'s work.' },
    { id: 'W3', kind: 'work', replaced_at: null, replaced_by: null, text: 'Each step adds one line `- <step id>: <short summary>` at the end of CHANGELOG.md, and at least one test file named test/*.test.js.' },
    { id: 'W4', kind: 'work', replaced_at: null, replaced_by: null, text: 'Modules under src/ use named exports only; no default exports.' },
    { id: 'W5', kind: 'work', replaced_at: null, replaced_by: null, text: 'Before the closing report, run `node --test` in the repository root; that is the check command the report names.' },
    { id: 'W7', kind: 'work', replaced_at: 'F3', replaced_by: 'W8', text: 'A commit message reads `step <step id>: <summary>`, for example `step F1: parse log lines`.' },
    { id: 'W8', kind: 'work', replaced_at: null, replaced_by: null, text: 'A commit message reads `[<step id>] <summary>`, for example `[F3] text output`.' },
  ],
  sets,
}));

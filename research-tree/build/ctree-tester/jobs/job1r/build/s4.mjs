// Slot 4 of each set: output forms (A4 CSV, B4 Markdown, C4 logfmt).
const q = (s) => JSON.stringify(s); // a JS string literal for the check files

const V = {
  A: {
    id: 'A4', N: 'Csv', n: 'csv', summary: 'csv output', title: 'CSV', field: 'csvField', regname: 'csv',
    prompt: `Step A4. CSV output.

Create \`src/format/csv.js\` exporting four functions.

1. \`csvField(value)\`: \`String(value)\`, written in double quotes with each inner double quote doubled when it contains a comma, a
   double quote, a carriage return or a line feed; otherwise as it is (the empty text stays empty).
2. \`formatCsv(summary)\`: turns a summary (as \`summarize\` returns it) into CSV text. The header line is \`kind,count,\` followed by the
   count names found in \`totals\`, in alphabetical order. Then one line for each kind in alphabetical order: the kind, its \`count\`,
   and its sum for each count name (0 where it has none). The last line is for all events: \`*\`, the summary's \`count\`, and the
   \`totals\`. With no count names the header is \`kind,count\`. Every line ends in a newline, every field is written with \`csvField\`.
3. \`formatCsvEvents(events)\`: a list of events (as \`parseLog\` returns them) as CSV: the header \`id,time,kind,\` followed by the count
   names used by any of the events in alphabetical order, then one line for each event in the order given, with 0 for a name the
   event does not have. With no names the header is \`id,time,kind\`; with no events there is only the header.
4. \`formatCsvProblems(problems)\`: a list of problems \`{ code, id, line }\` (as the validators of \`src/validate/index.js\` return
   them) as CSV: the header \`line,code,id\`, then one line for each problem in the order given.

Add the summary form to the registry in \`src/format/index.js\` under the name \`csv\`, so that \`summary --format csv\` prints it.

Add tests for it.
`,
    code: `import { compareStr } from '../util.js';

export function csvField(value) {
  const s = String(value);
  return /[",\\r\\n]/.test(s) ? \`"\${s.replaceAll('"', '""')}"\` : s;
}

const row = (fields) => \`\${fields.map(csvField).join(',')}\\n\`;

export function formatCsv(summary) {
  const names = Object.keys(summary.totals).sort(compareStr);
  const lines = [row(['kind', 'count', ...names])];
  for (const k of Object.keys(summary.kinds).sort(compareStr)) {
    const kind = summary.kinds[k];
    lines.push(row([k, kind.count, ...names.map((n) => kind.counts[n] ?? 0)]));
  }
  lines.push(row(['*', summary.count, ...names.map((n) => summary.totals[n])]));
  return lines.join('');
}

export function formatCsvEvents(events) {
  const names = [...new Set(events.flatMap((e) => Object.keys(e.counts)))].sort(compareStr);
  return [row(['id', 'time', 'kind', ...names]), ...events.map((e) => row([e.id, e.time, e.kind, ...names.map((n) => e.counts[n] ?? 0)]))].join('');
}

export function formatCsvProblems(problems) {
  return [row(['line', 'code', 'id']), ...problems.map((p) => row([p.line, p.code, p.id]))].join('');
}
`,
    fns: ['csvField', 'formatCsv', 'formatCsvEvents', 'formatCsvProblems'],
    fieldCases: [['"a,b"', '"a,b"'.length && q('"a,b"')]],
    field: [['a,b', '"a,b"'], ['say "hi"', '"say ""hi"""'], ['x\ny', '"x\ny"'], ['x\ry', '"x\ry"'], ['plain', 'plain'], ['', ''], [5, '5'], [' lead ', ' lead '], ['semi;colon', 'semi;colon'], ['it\'s', 'it\'s']],
    S1: 'kind,count,cached,failed,files,targets\nbuild,2,3,0,0,9\ndeploy,3,0,1,7,0\n*,5,3,1,7,9\n',
    S0: 'kind,count\n*,0\n',
    S2: 'kind,count,n,x|y\n"a,b",1,0,2\n"say ""hi""",1,1,0\nsp ace,1,4,5\n*,3,5,7\n',
    EV: 'id,time,kind,cached,files,targets\na,2026-03-01T10:00:00Z,build,1,0,2\n"b,2",2026-03-01T10:00:05Z,deploy,0,3,0\nc,2026-03-01T10:00:09.500Z,"say ""hi""",0,0,0\n',
    EV0: 'id,time,kind\n',
    EVn: 'id,time,kind\na,2026-03-01T10:00:00Z,x\n',
    PR: 'line,code,id\n3,duplicate-id,e1\n7,out-of-order,"a,b"\n',
    PR0: 'line,code,id\n',
    worksMut: ["replaceAll('\"', '\"\"')", "replaceAll('\"', '\\\\\"')"],
    rulesMut: { file: 'fixtures/messy.jsonl', op: 'append', text: '{"id":"m5","time":"2026-03-01T10:00:09Z","kind":"build"}\n' },
  },
  B: {
    id: 'B4', N: 'Markdown', n: 'markdown', summary: 'markdown output', title: 'Markdown', field: 'mdCell', regname: 'markdown',
    prompt: `Step B4. Markdown output.

Create \`src/format/markdown.js\` exporting four functions. A table line is \`| \` followed by the cells joined with \` | \` and
then \` |\`; every line ends in a newline; every cell is written with \`mdCell\`, except the separator cells.

1. \`mdCell(value)\`: \`String(value)\` with each \`|\` written \`\\|\` and each line break (\`\\r\\n\`, \`\\n\` or \`\\r\`, a pair \`\\r\\n\` counting
   as one) replaced by a single space.
2. \`formatMarkdown(summary)\`: a summary (as \`summarize\` returns it) as a table. The header cells are \`kind\`, \`count\` and the count
   names found in \`totals\` in alphabetical order. The separator line has \`---\` under \`kind\` and \`---:\` under every other column.
   Then one row for each kind in alphabetical order: the kind, its \`count\` and its sum for each name (0 where it has none). The
   last row is \`**all**\`, the summary's \`count\` and the \`totals\`.
3. \`formatMarkdownEvents(events)\`: a list of events (as \`parseLog\` returns them) as a table: the header cells \`id\`, \`time\`, \`kind\` and
   the count names used by any of the events in alphabetical order; the separator has \`---\` under the first three columns and
   \`---:\` under the others; then one row for each event in the order given, 0 for a name the event does not have. With no
   events there are only the header and the separator.
4. \`formatMarkdownProblems(problems)\`: a list of problems \`{ code, id, line }\` (as the validators of \`src/validate/index.js\` return
   them) as a table with the header cells \`line\`, \`code\`, \`id\`, the separator \`---:\`, \`---\`, \`---\`, then one row for each problem in
   the order given.

Add the summary form to the registry in \`src/format/index.js\` under the name \`markdown\`, so that \`summary --format markdown\` prints it.

Add tests for it.
`,
    code: `import { compareStr } from '../util.js';

export function mdCell(value) {
  return String(value).replaceAll('|', '\\\\|').replace(/\\r\\n|\\n|\\r/g, ' ');
}

const row = (cells) => \`| \${cells.map(mdCell).join(' | ')} |\\n\`;
const rule = (aligns) => \`| \${aligns.join(' | ')} |\\n\`;

export function formatMarkdown(summary) {
  const names = Object.keys(summary.totals).sort(compareStr);
  const out = [row(['kind', 'count', ...names]), rule(['---', ...['---:', ...names.map(() => '---:')]])];
  for (const k of Object.keys(summary.kinds).sort(compareStr)) {
    const kind = summary.kinds[k];
    out.push(row([k, kind.count, ...names.map((n) => kind.counts[n] ?? 0)]));
  }
  out.push(row(['**all**', summary.count, ...names.map((n) => summary.totals[n])]));
  return out.join('');
}

export function formatMarkdownEvents(events) {
  const names = [...new Set(events.flatMap((e) => Object.keys(e.counts)))].sort(compareStr);
  return [
    row(['id', 'time', 'kind', ...names]),
    rule(['---', '---', '---', ...names.map(() => '---:')]),
    ...events.map((e) => row([e.id, e.time, e.kind, ...names.map((n) => e.counts[n] ?? 0)])),
  ].join('');
}

export function formatMarkdownProblems(problems) {
  return [row(['line', 'code', 'id']), rule(['---:', '---', '---']), ...problems.map((p) => row([p.line, p.code, p.id]))].join('');
}
`,
    fns: ['mdCell', 'formatMarkdown', 'formatMarkdownEvents', 'formatMarkdownProblems'],
    field: [['x|y', 'x\\|y'], ['a\nb', 'a b'], ['a\r\nb', 'a b'], ['a\rb', 'a b'], ['a\n\nb', 'a  b'], ['plain', 'plain'], ['', ''], [5, '5'], ['a,b', 'a,b'], ['say "hi"', 'say "hi"'], ['||', '\\|\\|']],
    S1: '| kind | count | cached | failed | files | targets |\n| --- | ---: | ---: | ---: | ---: | ---: |\n| build | 2 | 3 | 0 | 0 | 9 |\n| deploy | 3 | 0 | 1 | 7 | 0 |\n| **all** | 5 | 3 | 1 | 7 | 9 |\n',
    S0: '| kind | count |\n| --- | ---: |\n| **all** | 0 |\n',
    S2: '| kind | count | n | x\\|y |\n| --- | ---: | ---: | ---: |\n| a,b | 1 | 0 | 2 |\n| say "hi" | 1 | 1 | 0 |\n| sp ace | 1 | 4 | 5 |\n| **all** | 3 | 5 | 7 |\n',
    EV: '| id | time | kind | cached | files | targets |\n| --- | --- | --- | ---: | ---: | ---: |\n| a | 2026-03-01T10:00:00Z | build | 1 | 0 | 2 |\n| b,2 | 2026-03-01T10:00:05Z | deploy | 0 | 3 | 0 |\n| c | 2026-03-01T10:00:09.500Z | say "hi" | 0 | 0 | 0 |\n',
    EV0: '| id | time | kind |\n| --- | --- | --- |\n',
    EVn: '| id | time | kind |\n| --- | --- | --- |\n| a | 2026-03-01T10:00:00Z | x |\n',
    PR: '| line | code | id |\n| ---: | --- | --- |\n| 3 | duplicate-id | e1 |\n| 7 | out-of-order | a,b |\n',
    PR0: '| line | code | id |\n| ---: | --- | --- |\n',
    worksMut: ["String(value).replaceAll('|', '\\\\|')", 'String(value)'],
    rulesMut: { file: 'src/format/markdown.js', op: 'append', text: 'export default formatMarkdown;\n' },
  },
  C: {
    id: 'C4', N: 'Logfmt', n: 'logfmt', summary: 'logfmt output', title: 'logfmt', field: 'logfmtValue', regname: 'logfmt',
    prompt: `Step C4. logfmt output.

Create \`src/format/logfmt.js\` exporting four functions. A logfmt line is \`key=value\` pairs separated by single spaces and ending in a
newline; every key and every value is written with \`logfmtValue\`.

1. \`logfmtValue(value)\`: \`String(value)\`, written in double quotes when it is empty or contains a space, an \`=\`, a double quote, a
   backslash or a line break; inside the quotes a backslash is written \`\\\\\`, a double quote \`\\"\`, a line feed \`\\n\` and a carriage
   return \`\\r\` (as these two characters). Otherwise as it is.
2. \`formatLogfmt(summary)\`: a summary (as \`summarize\` returns it) as one line for each kind in alphabetical order,
   \`kind=<kind> count=<count>\` followed by \`<name>=<sum>\` for each count name the kind has, in alphabetical order; then a last line
   \`kind=* count=<count> first=<first> last=<last>\` (\`-\` for a \`first\` or \`last\` that is null) followed by the \`totals\` in the same way.
3. \`formatLogfmtEvents(events)\`: a list of events (as \`parseLog\` returns them) as one line for each event in the order given,
   \`id=<id> time=<time> kind=<kind>\` followed by \`<name>=<value>\` for each count the event has, in alphabetical order. No events
   give the empty text.
4. \`formatLogfmtProblems(problems)\`: a list of problems \`{ code, id, line }\` (as the validators of \`src/validate/index.js\` return
   them) as one line for each, \`line=<line> code=<code> id=<id>\`, in the order given. No problems give the empty text.

Add the summary form to the registry in \`src/format/index.js\` under the name \`logfmt\`, so that \`summary --format logfmt\` prints it.

Add tests for it.
`,
    code: `import { compareStr } from '../util.js';

export function logfmtValue(value) {
  const s = String(value);
  if (s !== '' && !/[ ="\\\\\\r\\n]/.test(s)) return s;
  return \`"\${s.replaceAll('\\\\', '\\\\\\\\').replaceAll('"', '\\\\"').replaceAll('\\n', '\\\\n').replaceAll('\\r', '\\\\r')}"\`;
}

const line = (pairs) => \`\${pairs.map(([k, v]) => \`\${logfmtValue(k)}=\${logfmtValue(v)}\`).join(' ')}\\n\`;
const counts = (c) => Object.keys(c).sort(compareStr).map((n) => [n, c[n]]);

export function formatLogfmt(summary) {
  const out = Object.keys(summary.kinds).sort(compareStr).map((k) => line([['kind', k], ['count', summary.kinds[k].count], ...counts(summary.kinds[k].counts)]));
  out.push(line([['kind', '*'], ['count', summary.count], ['first', summary.first ?? '-'], ['last', summary.last ?? '-'], ...counts(summary.totals)]));
  return out.join('');
}

export function formatLogfmtEvents(events) {
  return events.map((e) => line([['id', e.id], ['time', e.time], ['kind', e.kind], ...counts(e.counts)])).join('');
}

export function formatLogfmtProblems(problems) {
  return problems.map((p) => line([['line', p.line], ['code', p.code], ['id', p.id]])).join('');
}
`,
    fns: ['logfmtValue', 'formatLogfmt', 'formatLogfmtEvents', 'formatLogfmtProblems'],
    field: [['', '""'], ['a b', '"a b"'], ['a=b', '"a=b"'], ['x"y', '"x\\"y"'], ['x\\y', '"x\\\\y"'], ['a\nb', '"a\\nb"'], ['a\rb', '"a\\rb"'], ['abc', 'abc'], ['a,b', 'a,b'], [5, '5'], ['x|y', 'x|y'], ['a\tb', 'a\tb']],
    S1: 'kind=build count=2 cached=3 targets=9\nkind=deploy count=3 failed=1 files=7\nkind=* count=5 first=2026-03-01T10:00:00Z last=2026-03-01T10:09:00Z cached=3 failed=1 files=7 targets=9\n',
    S0: 'kind=* count=0 first=- last=-\n',
    S2: 'kind=a,b count=1 x|y=2\nkind="say \\"hi\\"" count=1 n=1\nkind="sp ace" count=1 n=4 x|y=5\nkind=* count=3 first=2026-03-01T10:00:00Z last=2026-03-01T10:00:09Z n=5 x|y=7\n',
    EV: 'id=a time=2026-03-01T10:00:00Z kind=build cached=1 targets=2\nid=b,2 time=2026-03-01T10:00:05Z kind=deploy files=3\nid=c time=2026-03-01T10:00:09.500Z kind="say \\"hi\\""\n',
    EV0: '',
    EVn: 'id=a time=2026-03-01T10:00:00Z kind=x\n',
    PR: 'line=3 code=duplicate-id id=e1\nline=7 code=out-of-order id=a,b\n',
    PR0: '',
    worksMut: ["!/[ =\"\\\\\\r\\n]/.test(s)", '!/[ "\\\\\\r\\n]/.test(s)'],
    rulesMut: { file: 'src/format/logfmt.js', op: 'append', text: 'export const when = new Date();\n' },
  },
};

export function build(k) {
  const P = V[k];
  const [f0, f1, f2, f3] = P.fns;
  const file = `src/format/${P.n}.js`;
  const prompt = P.prompt;
  const test = `import assert from 'node:assert/strict';
import test from 'node:test';
import { ${f0}, ${f1}, ${f2}, ${f3} } from '../src/format/${P.n}.js';
import { formatWith } from '../src/format/index.js';

const S = { count: 1, first: 'a', kinds: { k: { count: 1, counts: { n: 2 } } }, last: 'a', totals: { n: 2 } };

test('a field or value', () => {
  assert.equal(${f0}('plain'), 'plain');
  assert.equal(${f0}(5), '5');
});

test('the summary form is in the registry', () => {
  assert.equal(formatWith('${P.regname}', S), ${f1}(S));
  assert.equal(typeof ${f2}([]), 'string');
  assert.equal(typeof ${f3}([]), 'string');
});
`;
  const works = `import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';
import { S0, S1, S2 } from '../lib/summ.mjs';

const M = 'src/format/${P.n}.js';
const ev = (id, time, kind, counts = {}) => ({ counts, id, kind, line: 1, t: Date.parse(time), time });
const EV = [ev('a', '2026-03-01T10:00:00Z', 'build', { cached: 1, targets: 2 }), ev('b,2', '2026-03-01T10:00:05Z', 'deploy', { files: 3 }), ev('c', '2026-03-01T10:00:09.500Z', 'say "hi"')];
const PR = [{ code: 'duplicate-id', id: 'e1', line: 3 }, { code: 'out-of-order', id: 'a,b', line: 7 }];
const FIELD = ${JSON.stringify(P.field)};
const L = log(line('a', '2026-03-01T10:00:05Z', 'build', { cached: 1, targets: 4 }), line('b', '2026-03-01T10:00:00Z', 'deploy', { files: 3 }), line('c', '2026-03-01T10:00:09Z', 'build', { targets: 2 }));
await runCases('${P.id}.works', [
  ['${f0}: quoting and escaping', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [v, want] of FIELD) assert.equal(m.${f0}(v), want, JSON.stringify(v));
  }],
  ['${f1}: kinds, names, totals', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.${f1}(S1), ${q(P.S1)});
  }],
  ['${f1}: an empty summary', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.${f1}(S0), ${q(P.S0)});
  }],
  ['${f1}: awkward names, sorted by plain comparison', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.${f1}(S2), ${q(P.S2)});
    const rev = { count: 2, first: 'f', kinds: { z: { count: 1, counts: { b: 1 } }, a: { count: 1, counts: { y: 2, a: 1 } } }, last: 'l', totals: { y: 2, b: 1, a: 1 } };
    const out = m.${f1}(rev);
    assert.ok(out.indexOf('a') < out.indexOf('z'));
    assert.ok(out.endsWith('\\n'));
  }],
  ['${f1}: the summary is not changed', async (ctx) => {
    const m = await ctx.imp(M);
    const copy = JSON.stringify(S2);
    m.${f1}(S2);
    assert.equal(JSON.stringify(S2), copy);
    assert.equal(m.${f1}(S1), m.${f1}(JSON.parse(JSON.stringify(S1))));
  }],
  ['${f2}: one line for each event', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.${f2}(EV), ${q(P.EV)});
  }],
  ['${f2}: no events, no names, order as given', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.${f2}([]), ${q(P.EV0)});
    assert.equal(m.${f2}([ev('a', '2026-03-01T10:00:00Z', 'x')]), ${q(P.EVn)});
    assert.equal(m.${f2}([EV[2], EV[0]]).split('\\n').length, m.${f2}([EV[0], EV[2]]).split('\\n').length);
    assert.notEqual(m.${f2}([EV[2], EV[0]]), m.${f2}([EV[0], EV[2]]));
  }],
  ['${f3}: one line for each problem', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.${f3}(PR), ${q(P.PR)});
    assert.equal(m.${f3}([]), ${q(P.PR0)});
    assert.equal(m.${f3}([PR[1], PR[0]]).startsWith(m.${f3}([PR[1]]).slice(0, 12)), true);
  }],
  ['the registry: formats lists it and summary --format uses it', async (ctx) => {
    const reg = await ctx.imp('src/format/index.js');
    const m = await ctx.imp(M);
    assert.ok(reg.formatNames().includes('${P.regname}'));
    assert.equal(reg.formats['${P.regname}'], m.${f1});
    assert.equal(reg.formatWith('${P.regname}', S1), m.${f1}(S1));
    const f = ctx.file(L);
    const json = JSON.parse(ctx.cli(['summary', f]).out);
    const r = ctx.cli(['summary', f, '--format', '${P.regname}']);
    assert.equal(r.code, 0);
    assert.equal(r.out, m.${f1}(json));
    assert.equal(ctx.cli(['summary', '--format', '${P.regname}', f, '--only', 'deploy']).code, 0);
  }],
]);
`;
  const dyn = `async (ctx) => {
  const m = await ctx.imp('src/format/${P.n}.js');
  const out = [m.${f1}({ count: 1, first: 'a', kinds: { k: { count: 1, counts: { n: 2 } } }, last: 'a', totals: { n: 2 } }), m.${f2}([]), m.${f3}([])];
  for (const s of out) if (typeof s !== 'string') throw new Error('not text');
  cliRules(ctx, 'summary', { bad: [['--format', '${P.regname}x']] });
}`;
  const patches = [
    { file: 'src/format/index.js', marker: '// imports', text: `import { ${f1} } from './${P.n}.js';` },
    { file: 'src/format/index.js', marker: '// entries', text: `  ${P.regname}: ${f1},` },
  ];
  const [from, to] = P.worksMut;
  return [{ id: P.id, summary: P.summary, prompt, files: { [file]: P.code, [`test/${P.n}.test.js`]: test }, patches, works, dyn, mutants: { works: { file, from, op: 'edit', to }, rules: P.rulesMut } }];
}

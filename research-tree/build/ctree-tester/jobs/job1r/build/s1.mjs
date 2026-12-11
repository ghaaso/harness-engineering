// Slot 1 of each set: the reader of one event kind (A1, B1, C1).
export const fill = (s, P) => s.replace(/@(\w+)@/g, (_, k) => {
  if (!(k in P)) throw new Error(`no ${k}`);
  return P[k];
});
export const sets1 = {
  A: { id: 'A1', K: 'deploy', Kp: 'Deploy', R: 'files', O: 'failed', X: 'secs', D: 'ok', DIG: 3, Dw: 'ok', Ow: 'failed', eg: 'd1: 3/4 ok, 25.0% failed', rulesMut: 'default', worstNote: 'the highest share failed' },
  B: { id: 'B1', K: 'build', Kp: 'Build', R: 'targets', O: 'cached', X: 'ms', D: 'built', DIG: 2, Dw: 'built', Ow: 'cached', eg: 'b1: 3/8 built, 62.5% cached', rulesMut: 'clock', worstNote: 'the highest share cached' },
  C: { id: 'C1', K: 'request', Kp: 'Request', R: 'calls', O: 'errors', X: 'retries', D: 'good', DIG: 4, Dw: 'good', Ow: 'errors', eg: 'r1: 38/40 good, 5.0% errors', rulesMut: 'changelog', worstNote: 'the highest share of errors' },
};

export function slot1(P) {
  const f = (s) => fill(s, P);
  const prompt = f(`Step @id@. Read @K@ events.

Create \`src/kinds/@K@.js\` for the events of kind \`@K@\` in a log. It exports five functions.

1. \`read@Kp@s(text)\` returns \`{ errors, records }\`. It reads the text with \`parseLog\` and keeps the errors it reports. Events
of other kinds are ignored. A @K@ event needs \`counts.@R@\` of at least 1; \`counts.@O@\` is optional (0 if absent) and must not
exceed \`@R@\`; \`counts.@X@\` is optional (0 if absent) with any value; other counts are ignored. An event that breaks this
adds \`{ code: 'bad-counts', line }\` to the errors. Errors come out sorted by line.

A good event gives a record \`{ @D@, @O@, @R@, @X@, id, rate, t, time }\` (its keys in alphabetical order, as the standing rule
says), with \`@D@\` = @R@ - @O@, \`@R@\`, \`@O@\` and \`@X@\` the counts, \`rate\` = @O@ / @R@ rounded to @DIG@ decimal places, and
\`t\`, \`time\` and \`id\` those of the event. Records are sorted by \`t\`, ties by \`id\` (plain string comparison).

2. \`describe@Kp@(record)\` returns \`<id>: <@D@>/<@R@> @Dw@, <percent> failed\`-like text in this exact form: \`<id>: <@D@>/<@R@> @Dw@,
<percent>% @Ow@\`, where \`<percent>\` is \`@O@ / @R@ * 100\` written with \`toFixed(1)\`, for example \`@eg@\`.

3. \`summarize@Kp@s(records)\` returns \`{ @O@Total, @R@Total, @X@Total, count, rate, worst }\` for a list of records: the three
sums, the number of records, \`rate\` = the sum of @O@ over the sum of @R@ rounded to @DIG@ decimal places (0 for no records), and
\`worst\`, the \`id\` of the record with @worstNote@ (its \`rate\`; ties go to the smaller \`id\` by plain string comparison;
\`null\` for no records).

4. \`group@Kp@s(records, unit)\` groups records by the start of their hour (\`unit\` is \`'hour'\`) or day (\`'day'\`), using
\`floorTo\` and \`formatTime\` of \`src/time.js\`. It returns an array of \`{ @O@, @R@, count, key }\`, one for each period that has
records, sorted by \`key\`, where \`key\` is the period's start as \`formatTime\` writes it and \`@O@\`, \`@R@\` are sums over the
records of the period. Any other \`unit\` is a \`RangeError\`.

5. \`@K@ToLine(record)\` returns the log line (without a newline) that \`read@Kp@s\` reads back as the same record: JSON with
the keys \`counts\`, \`id\`, \`kind\`, \`time\` in alphabetical order; \`counts\` holds \`@R@\` always and \`@O@\` and \`@X@\` only when they
are not 0, its keys in alphabetical order.

Then add the reader to the registry in \`src/kinds/index.js\` under the name \`@K@\`, so that \`readKind('@K@', text)\` gives what
\`read@Kp@s(text)\` gives and \`kindNames()\` lists it.

Add tests for it.
`).replace(/<id>: <@D@>.*?\n\n/s, '');
  // the second sentence of item 2 above is rewritten in plain form below
  const prompt2 = f(`Step @id@. Read @K@ events.

Create \`src/kinds/@K@.js\` for the events of kind \`@K@\` in a log. It exports five functions.

1. \`read@Kp@s(text)\` returns \`{ errors, records }\`. It reads the text with \`parseLog\` and keeps the errors it reports. Events
of other kinds are ignored. A @K@ event needs \`counts.@R@\` of at least 1; \`counts.@O@\` is optional (0 if absent) and must not
exceed \`@R@\`; \`counts.@X@\` is optional (0 if absent) with any value; other counts are ignored. An event that breaks this
adds \`{ code: 'bad-counts', line }\` to the errors. Errors come out sorted by line.

A good event gives a record \`{ @D@, @O@, @R@, @X@, id, rate, t, time }\` (its keys in alphabetical order, as the standing rule
says), with \`@D@\` = @R@ - @O@, \`@R@\`, \`@O@\` and \`@X@\` the counts, \`rate\` = @O@ / @R@ rounded to @DIG@ decimal places, and
\`t\`, \`time\` and \`id\` those of the event. Records are sorted by \`t\`, ties by \`id\` (plain string comparison).

2. \`describe@Kp@(record)\` returns \`<id>: <@D@>/<@R@> @Dw@, <percent>% @Ow@\`, where \`<percent>\` is \`@O@ / @R@ * 100\` written with
\`toFixed(1)\`, for example \`@eg@\`.

3. \`summarize@Kp@s(records)\` returns \`{ @O@Total, @R@Total, @X@Total, count, rate, worst }\` for a list of records: the three
sums, the number of records, \`rate\` = the sum of @O@ over the sum of @R@ rounded to @DIG@ decimal places (0 for no records), and
\`worst\`, the \`id\` of the record with @worstNote@ (its \`rate\`; ties go to the smaller \`id\` by plain string comparison;
\`null\` for no records).

4. \`group@Kp@s(records, unit)\` groups records by the start of their hour (\`unit\` is \`'hour'\`) or day (\`'day'\`), using
\`floorTo\` and \`formatTime\` of \`src/time.js\`. It returns an array of \`{ @O@, @R@, count, key }\`, one for each period that has
records, sorted by \`key\`, where \`key\` is the period's start as \`formatTime\` writes it and \`@O@\`, \`@R@\` are sums over the
records of the period. Any other \`unit\` is a \`RangeError\`.

5. \`@K@ToLine(record)\` returns the log line (without a newline) that \`read@Kp@s\` reads back as the same record: JSON with
the keys \`counts\`, \`id\`, \`kind\`, \`time\` in alphabetical order; \`counts\` holds \`@R@\` always and \`@O@\` and \`@X@\` only when they
are not 0, its keys in alphabetical order.

Then add the reader to the registry in \`src/kinds/index.js\` under the name \`@K@\`, so that \`readKind('@K@', text)\` gives what
\`read@Kp@s(text)\` gives and \`kindNames()\` lists it.

Add tests for it.
`);
  const code = f(`import { parseLog } from '../parse.js';
import { floorTo, formatTime } from '../time.js';
import { compareStr, round, sortedObject } from '../util.js';

export function read@Kp@s(text) {
  const parsed = parseLog(text);
  const errors = [...parsed.errors];
  const records = [];
  for (const e of parsed.events) {
    if (e.kind !== '@K@') continue;
    const req = e.counts.@R@;
    const opt = e.counts.@O@ ?? 0;
    if (req === undefined || req < 1 || opt > req) {
      errors.push({ code: 'bad-counts', line: e.line });
      continue;
    }
    records.push(sortedObject({ @D@: req - opt, @O@: opt, @R@: req, @X@: e.counts.@X@ ?? 0, id: e.id, rate: round(opt / req, @DIG@), t: e.t, time: e.time }));
  }
  errors.sort((a, b) => a.line - b.line);
  records.sort((a, b) => a.t - b.t || compareStr(a.id, b.id));
  return { errors, records };
}

export function describe@Kp@(r) {
  return \`\${r.id}: \${r.@D@}/\${r.@R@} @Dw@, \${((r.@O@ / r.@R@) * 100).toFixed(1)}% @Ow@\`;
}

export function summarize@Kp@s(records) {
  let @O@Total = 0;
  let @R@Total = 0;
  let @X@Total = 0;
  let worst = null;
  for (const r of records) {
    @O@Total += r.@O@;
    @R@Total += r.@R@;
    @X@Total += r.@X@;
    if (worst === null || r.rate > worst.rate || (r.rate === worst.rate && compareStr(r.id, worst.id) < 0)) worst = r;
  }
  return sortedObject({ @O@Total, @R@Total, @X@Total, count: records.length, rate: @R@Total === 0 ? 0 : round(@O@Total / @R@Total, @DIG@), worst: worst ? worst.id : null });
}

export function group@Kp@s(records, unit) {
  if (unit !== 'hour' && unit !== 'day') throw new RangeError(\`unknown unit \${unit}\`);
  const groups = new Map();
  for (const r of records) {
    const key = formatTime(floorTo(r.t, unit));
    if (!groups.has(key)) groups.set(key, { @O@: 0, @R@: 0, count: 0, key });
    const g = groups.get(key);
    g.@O@ += r.@O@;
    g.@R@ += r.@R@;
    g.count += 1;
  }
  return [...groups.values()].sort((a, b) => compareStr(a.key, b.key)).map(sortedObject);
}

export function @K@ToLine(r) {
  const counts = { @R@: r.@R@ };
  if (r.@O@ !== 0) counts.@O@ = r.@O@;
  if (r.@X@ !== 0) counts.@X@ = r.@X@;
  return JSON.stringify({ counts: sortedObject(counts), id: r.id, kind: '@K@', time: r.time });
}
`);
  const test = f(`import assert from 'node:assert/strict';
import test from 'node:test';
import { @K@ToLine, describe@Kp@, read@Kp@s } from '../src/kinds/@K@.js';
import { readKind } from '../src/kinds/index.js';

test('reads one record', () => {
  const r = read@Kp@s('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"@K@","counts":{"@R@":4,"@O@":1}}\\n');
  assert.deepEqual(r.errors, []);
  assert.equal(r.records[0].@D@, 3);
  assert.equal(describe@Kp@(r.records[0]).startsWith('a: 3/4'), true);
});

test('round trip and registry', () => {
  const r = read@Kp@s('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"@K@","counts":{"@R@":4}}');
  assert.deepEqual(read@Kp@s(@K@ToLine(r.records[0])).records, r.records);
  assert.deepEqual(readKind('@K@', ''), { errors: [], records: [] });
});
`);
  const T = '2026-03-01T10:00:00Z';
  const works = f(`import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';

const K = '@K@';
const M = 'src/kinds/@K@.js';
const L = (id, time, counts) => line(id, time, K, counts);
const rnd = (x) => Math.round(x * 10 ** @DIG@) / 10 ** @DIG@;
const mk = (id, time, req, opt = 0, x = 0) => ({ @D@: req - opt, @O@: opt, @R@: req, @X@: x, id, rate: rnd(opt / req), t: Date.parse(time), time });
const C = (req, opt, x) => {
  const c = { @R@: req };
  if (opt !== undefined) c.@O@ = opt;
  if (x !== undefined) c.@X@ = x;
  return c;
};
const sorted = (o) => JSON.stringify(Object.keys(o)) === JSON.stringify([...Object.keys(o)].sort());
await runCases('@id@.works', [
  ['a record with derived numbers, keys in order', async (ctx) => {
    const m = await ctx.imp(M);
    const r = m.read@Kp@s(log(L('a', '${T}', C(4, 1, 9))));
    assert.deepEqual(r.errors, []);
    assert.deepEqual(r.records, [mk('a', '${T}', 4, 1, 9)]);
    assert.ok(sorted(r.records[0]));
  }],
  ['optional counts default to zero, other counts are ignored', async (ctx) => {
    const m = await ctx.imp(M);
    const r = m.read@Kp@s(log(L('a', '${T}', { @R@: 5, zzz: 7 })));
    assert.deepEqual(r.records, [mk('a', '${T}', 5)]);
    assert.deepEqual(r.errors, []);
  }],
  ['the rate is rounded to @DIG@ places', async (ctx) => {
    const m = await ctx.imp(M);
    const r = m.read@Kp@s(log(L('a', '${T}', C(3, 1)), L('b', '2026-03-01T10:00:01Z', C(3, 2)), L('c', '2026-03-01T10:00:02Z', C(7, 1))));
    assert.deepEqual(r.records.map((x) => x.rate), [rnd(1 / 3), rnd(2 / 3), rnd(1 / 7)]);
  }],
  ['other kinds are skipped without error', async (ctx) => {
    const m = await ctx.imp(M);
    const r = m.read@Kp@s(log(line('z', '${T}', 'other', { @R@: 0 }), L('a', '2026-03-01T10:00:01Z', C(2, 0))));
    assert.deepEqual(r.errors, []);
    assert.deepEqual(r.records.map((x) => x.id), ['a']);
  }],
  ['bad counts are errors on the right lines', async (ctx) => {
    const m = await ctx.imp(M);
    const r = m.read@Kp@s(log(L('a', '${T}', C(2, 3)), L('b', '2026-03-01T10:00:01Z', { other: 1 }), L('c', '2026-03-01T10:00:02Z', C(0, 0)), L('d', '2026-03-01T10:00:03Z', C(2, 1)), L('e', '2026-03-01T10:00:04Z', C(2, 2)), L('f', '2026-03-01T10:00:05Z', { @O@: 1 })));
    assert.deepEqual(r.errors, [{ code: 'bad-counts', line: 1 }, { code: 'bad-counts', line: 2 }, { code: 'bad-counts', line: 3 }, { code: 'bad-counts', line: 6 }]);
    assert.deepEqual(r.records.map((x) => x.id), ['d', 'e']);
  }],
  ['parse errors are carried; errors and records sorted', async (ctx) => {
    const m = await ctx.imp(M);
    const r = m.read@Kp@s(log(L('b', '2026-03-01T10:00:05Z', C(2, 1)), 'garbage', L('a', '2026-03-01T10:00:05Z', C(2, 1)), L('c', '2026-03-01T10:00:01Z', C(9, 3)), L('e', '2026-03-01T10:00:00Z', C(1, 2)), '{"id":"q"}'));
    assert.deepEqual(r.errors, [{ code: 'bad-json', line: 2 }, { code: 'bad-counts', line: 5 }, { code: 'missing-field', line: 6 }]);
    assert.deepEqual(r.records.map((x) => x.id), ['c', 'a', 'b']);
    assert.deepEqual(m.read@Kp@s(''), { errors: [], records: [] });
  }],
  ['describe', async (ctx) => {
    const m = await ctx.imp(M);
    const one = (req, opt) => m.describe@Kp@(m.read@Kp@s(log(L('a', '${T}', C(req, opt)))).records[0]);
    assert.equal(one(3, 1), \`a: 2/3 @Dw@, 33.3% @Ow@\`);
    assert.equal(one(8, 3), 'a: 5/8 @Dw@, 37.5% @Ow@');
    assert.equal(one(5, 0), 'a: 5/5 @Dw@, 0.0% @Ow@');
    assert.equal(one(2, 2), 'a: 0/2 @Dw@, 100.0% @Ow@');
  }],
  ['summarize', async (ctx) => {
    const m = await ctx.imp(M);
    const { records } = m.read@Kp@s(log(L('a', '${T}', C(4, 1, 5)), L('b', '2026-03-01T10:00:01Z', C(6, 3, 2)), L('c', '2026-03-01T10:00:02Z', C(10, 0))));
    const s = m.summarize@Kp@s(records);
    assert.deepEqual(s, { @O@Total: 4, @R@Total: 20, @X@Total: 7, count: 3, rate: rnd(4 / 20), worst: 'b' });
    assert.ok(sorted(s));
  }],
  ['summarize: empty, ties, worst by rate', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.summarize@Kp@s([]), { @O@Total: 0, @R@Total: 0, @X@Total: 0, count: 0, rate: 0, worst: null });
    const r = m.read@Kp@s(log(L('z', '${T}', C(4, 2)), L('m', '2026-03-01T10:00:01Z', C(10, 5)), L('k', '2026-03-01T10:00:02Z', C(3, 1)))).records;
    assert.equal(m.summarize@Kp@s(r).worst, 'm');
    const r2 = m.read@Kp@s(log(L('x', '${T}', C(4, 0)), L('w', '2026-03-01T10:00:01Z', C(9, 0)))).records;
    assert.equal(m.summarize@Kp@s(r2).worst, 'w');
    const r3 = m.read@Kp@s(log(L('x', '${T}', C(4, 1)), L('y', '2026-03-01T10:00:01Z', C(5, 4)))).records;
    assert.equal(m.summarize@Kp@s(r3).worst, 'y');
  }],
  ['group by hour and day', async (ctx) => {
    const m = await ctx.imp(M);
    const { records } = m.read@Kp@s(log(L('a', '2026-03-01T10:05:00Z', C(4, 1)), L('b', '2026-03-01T10:55:00.500Z', C(6, 3)), L('c', '2026-03-01T12:00:00Z', C(2, 0)), L('d', '2026-03-02T01:00:00Z', C(5, 5))));
    const h = m.group@Kp@s(records, 'hour');
    assert.deepEqual(h, [{ @O@: 4, @R@: 10, count: 2, key: '2026-03-01T10:00:00Z' }, { @O@: 0, @R@: 2, count: 1, key: '2026-03-01T12:00:00Z' }, { @O@: 5, @R@: 5, count: 1, key: '2026-03-02T01:00:00Z' }]);
    const d = m.group@Kp@s(records, 'day');
    assert.deepEqual(d, [{ @O@: 4, @R@: 12, count: 3, key: '2026-03-01T00:00:00Z' }, { @O@: 5, @R@: 5, count: 1, key: '2026-03-02T00:00:00Z' }]);
    assert.ok(sorted(h[0]));
    assert.deepEqual(m.group@Kp@s([], 'day'), []);
  }],
  ['group: wrong units', async (ctx) => {
    const m = await ctx.imp(M);
    for (const u of ['minute', 'week', '', undefined, 'toString']) assert.throws(() => m.group@Kp@s([], u), RangeError, String(u));
  }],
  ['the line form', async (ctx) => {
    const m = await ctx.imp(M);
    const { records } = m.read@Kp@s(log(L('a', '${T}', C(4, 1, 9)), L('b', '2026-03-01T10:00:01.250Z', C(4))));
    assert.equal(m.@K@ToLine(records[0]), JSON.stringify({ counts: Object.fromEntries(['@O@', '@R@', '@X@'].sort().map((k) => [k, { @O@: 1, @R@: 4, @X@: 9 }[k]])), id: 'a', kind: '@K@', time: '${T}' }));
    assert.equal(m.@K@ToLine(records[1]), '{"counts":{"@R@":4},"id":"b","kind":"@K@","time":"2026-03-01T10:00:01.250Z"}');
    assert.deepEqual(m.read@Kp@s(\`\${m.@K@ToLine(records[0])}\\n\${m.@K@ToLine(records[1])}\\n\`).records, records);
  }],
  ['the registry lists the reader', async (ctx) => {
    const reg = await ctx.imp('src/kinds/index.js');
    const m = await ctx.imp(M);
    const text = log(L('a', '${T}', C(4, 1)), 'bad');
    assert.deepEqual(reg.readKind(K, text), m.read@Kp@s(text));
    assert.ok(reg.kindNames().includes(K));
    assert.equal(reg.readers[K], m.read@Kp@s);
  }],
]);
`);
  const patches = [
    { file: 'src/kinds/index.js', marker: '// imports', text: f("import { read@Kp@s } from './@K@.js';") },
    { file: 'src/kinds/index.js', marker: '// entries', text: f('  @K@: read@Kp@s,') },
  ];
  const dyn = f(`async (ctx) => {
  const m = await ctx.imp('src/kinds/@K@.js');
  for (const g of [...garbage, messy, \`\${line('a', '2026-03-01T10:00:00Z', '@K@', { @R@: 3, @O@: 1 })}\\n\`]) {
    const r = m.read@Kp@s(g);
    assertSorted(r, 'result');
    for (const e of r.errors) if (!CODES.includes(e.code)) throw new Error(\`error code \${e.code}\`);
    assertSorted(m.summarize@Kp@s(r.records), 'summary');
    assertSorted(m.group@Kp@s(r.records, 'day'), 'groups');
  }
}`);
  const mutants = {
    works: { file: `src/kinds/${P.K}.js`, from: f('round(opt / req, @DIG@)'), op: 'edit', to: f('round(opt / req, @DIG@ - 1)') },
    rules: P.rulesMut === 'default' ? { file: `src/kinds/${P.K}.js`, op: 'append', text: f('export default read@Kp@s;\n') }
      : P.rulesMut === 'clock' ? { file: `src/kinds/${P.K}.js`, op: 'append', text: 'export const startedAt = Date.now();\n' } : { op: 'changelog-drop' },
  };
  return { id: P.id, summary: `read ${P.K} events`, prompt: prompt2, files: { [`src/kinds/${P.K}.js`]: code, [`test/${P.K}.test.js`]: test }, patches, works, mutants, dyn };
}

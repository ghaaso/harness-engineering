import assert from 'node:assert/strict';
import { runCases, ev as evh } from '../lib/h.mjs';
import { line as __line } from '../lib/h.mjs';

const M = 'src/validate/duplicates.js';
const ev = (id, time, kind, counts, line) => evh(id, time, kind, counts, line);
const E = [ev('a', '2026-03-01T10:00:00Z', 'k', {}, 1), ev('b', '2026-03-01T10:00:01Z', 'k', {}, 2), ev('a', '2026-03-01T10:00:02Z', 'k', {}, 3), ev('c', '2026-03-01T10:00:03Z', 'k', {}, 5), ev('a', '2026-03-01T10:00:04Z', 'k', {}, 6), ev('b', '2026-03-01T10:00:05Z', 'k', {}, 7)];
const lines = (l) => l.map((e) => e.line).join(',');
const __FX = [["b","2026-03-01T10:00:00Z","k",{}],["a","2026-03-01T10:00:01Z","k",{}],["c","2026-03-01T10:00:02Z","k",{}],["a","2026-03-01T10:00:03Z","k",{}],["b","2026-03-01T10:00:04Z","k",{}],["a","2026-03-01T10:00:05Z","k",{}],["d","2026-03-01T10:00:06Z","k",{}],["c","2026-03-01T10:00:07Z","k",{}],["a","2026-03-01T10:00:08Z","k",{}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __COLS = [["id","str"],["count","num"],["lines","str"]];
const __BASE = [];
const __cell = (v, fmt) => (fmt === 'csv' && /[",\r\n]/.test(String(v)) ? `"${String(v).replaceAll('"', '""')}"` : String(v));
const __render = (rows, fmt = 'text', header = false, cols = __COLS.map(([c]) => c)) => {
  if (fmt === 'json') return `${JSON.stringify(rows.map((r) => Object.fromEntries([...cols].sort().map((k) => [k, r[k]]))), null, 2)}\n`;
  const sep = fmt === 'csv' ? ',' : '\t';
  const lines = rows.map((r) => cols.map((c) => __cell(r[c], fmt)).join(sep));
  if (header) lines.unshift(cols.map((c) => __cell(c, fmt)).join(sep));
  return lines.map((l) => `${l}\n`).join('');
};
const __sort = (rows, key, desc) => {
  const num = __COLS.find(([c]) => c === key)[1] === 'num';
  const sign = desc ? -1 : 1;
  return rows.map((r, i) => [r, i]).sort((a, b) => sign * (num ? a[0][key] - b[0][key] : a[0][key] < b[0][key] ? -1 : a[0][key] > b[0][key] ? 1 : 0) || a[1] - b[1]).map(([r]) => r);
};
const __rows = async (ctx, events, o) => {
  const m = await ctx.imp('src/validate/duplicates.js');
  return m.duplicateGroups(events).filter((g) => g.count >= (o.min ?? 2)).map((g) => ({ count: g.count, id: g.id, lines: g.lines.join(';') }));
};
const __base = async (ctx, o = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  return __rows(ctx, parseLog(__LOG).events, o);
};
const __go = (ctx, extra, input) => ctx.cli(['duplicates', ctx.file(__LOG), ...__BASE, ...extra], input);
await runCases('A5.works', [
  ['checkDuplicates', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.checkDuplicates(E), [{ code: 'duplicate-id', id: 'a', line: 3 }, { code: 'duplicate-id', id: 'a', line: 6 }, { code: 'duplicate-id', id: 'b', line: 7 }]);
    assert.deepEqual(m.checkDuplicates([]), []);
    assert.deepEqual(m.checkDuplicates(E.slice(0, 2)), []);
    assert.deepEqual(m.checkDuplicates([E[0], E[0]]).map((p) => p.line), [1]);
    assert.deepEqual(m.checkDuplicates([E[2], E[0]]).map((p) => p.line), [1]);
  }],
  ['checkDuplicates: problems sorted by line, same-id ids differ by case', async (ctx) => {
    const m = await ctx.imp(M);
    const odd = [E[5], E[3], E[1], E[0], E[4], E[2]];
    assert.deepEqual(m.checkDuplicates(odd).map((p) => p.line), [2, 3, 6]);
    assert.deepEqual(m.checkDuplicates([ev('A', '2026-03-01T10:00:00Z', 'k', {}, 1), ev('a', '2026-03-01T10:00:00Z', 'k', {}, 2)]), []);
  }],
  ['duplicateGroups', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.duplicateGroups(E), [{ count: 3, id: 'a', lines: [1, 3, 6] }, { count: 2, id: 'b', lines: [2, 7] }]);
    assert.deepEqual(m.duplicateGroups([E[1], E[3]]), []);
    assert.deepEqual(m.duplicateGroups([]), []);
    assert.deepEqual(m.duplicateGroups([E[5], E[4], E[2], E[1], E[0]]), [{ count: 3, id: 'a', lines: [1, 3, 6] }, { count: 2, id: 'b', lines: [2, 7] }]);
    const zs = [ev('z', '2026-03-01T10:00:00Z', 'k', {}, 1), ev('Z', '2026-03-01T10:00:00Z', 'k', {}, 2), ev('Z', '2026-03-01T10:00:00Z', 'k', {}, 3), ev('z', '2026-03-01T10:00:00Z', 'k', {}, 4)];
    assert.deepEqual(m.duplicateGroups(zs).map((g) => g.id), ['Z', 'z']);
  }],
  ['uniqueEvents and isUnique', async (ctx) => {
    const m = await ctx.imp(M);
    const u = m.uniqueEvents(E);
    assert.equal(lines(u), '1,2,5');
    assert.ok(u.every((e) => E.includes(e)));
    assert.deepEqual(m.uniqueEvents([]), []);
    assert.equal(m.isUnique(E), false);
    assert.equal(m.isUnique(u), true);
    assert.equal(m.isUnique([]), true);
    assert.notEqual(m.uniqueEvents(u), u);
  }],
  ['dedupe', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(lines(m.dedupe(E)), '1,2,5');
    assert.equal(lines(m.dedupe(E, 'first')), '1,2,5');
    assert.equal(lines(m.dedupe(E, 'last')), '5,6,7');
    assert.equal(lines(m.dedupe(E.slice(0, 3), 'last')), '2,3');
    assert.deepEqual(m.dedupe([], 'last'), []);
    for (const k of ['x', '', null, 'First']) assert.throws(() => m.dedupe(E, k), RangeError, String(k));
    assert.throws(() => m.dedupe([], 'x'), RangeError);
  }],
  ['bad arguments, nothing changed', async (ctx) => {
    const m = await ctx.imp(M);
    for (const bad of [null, undefined, 'x', {}, 5]) {
      assert.throws(() => m.checkDuplicates(bad), TypeError);
      assert.throws(() => m.duplicateGroups(bad), TypeError);
      assert.throws(() => m.uniqueEvents(bad), TypeError);
      assert.throws(() => m.dedupe(bad), TypeError);
      assert.throws(() => m.isUnique(bad), TypeError);
    }
    const copy = JSON.stringify(E);
    m.checkDuplicates(E);
    m.duplicateGroups(E);
    m.dedupe(E, 'last');
    assert.equal(JSON.stringify(E), copy);
  }],
  ['the registry and the check subcommand', async (ctx) => {
    const reg = await ctx.imp('src/validate/index.js');
    const m = await ctx.imp(M);
    assert.ok(reg.validatorNames().includes('duplicates'));
    assert.deepEqual(reg.runValidators(E, ['duplicates']), m.checkDuplicates(E));
    const f = ctx.file(E.map((e) => JSON.stringify({ counts: e.counts, id: e.id, kind: e.kind, time: e.time })).join('\n'));
    const r = ctx.cli(['check', f, '--validators', 'duplicates']);
    assert.equal(r.code, 0);
    assert.equal(r.out, 'line 3: duplicate-id a\nline 5: duplicate-id a\nline 6: duplicate-id b\n');
    assert.equal(ctx.cli(['check', f, '--validators', 'duplicates,duplicates']).code, 0);
  }],
  ['duplicates: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['duplicates: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['duplicates: --offset and --limit', async (ctx) => {
    const rows = await __base(ctx);
    const key = __COLS[__COLS.length - 1][0];
    assert.equal(__go(ctx, ['--limit', '2']).out, __render(rows.slice(0, 2)));
    assert.equal(__go(ctx, ['--offset', '1']).out, __render(rows.slice(1)));
    assert.equal(__go(ctx, ['--offset', '1', '--limit', '1']).out, __render(rows.slice(1, 2)));
    assert.equal(__go(ctx, ['--offset', '0']).out, __render(rows));
    assert.equal(__go(ctx, ['--offset', '999']).out, '');
    assert.equal(__go(ctx, ['--limit', '999']).out, __render(rows));
    assert.equal(__go(ctx, ['--sort', key, '--desc', '--offset', '1', '--limit', '2']).out, __render(__sort(rows, key, true).slice(1, 3)));
  }],
  ['duplicates: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['duplicates: --columns', async (ctx) => {
    const rows = await __base(ctx);
    const names = __COLS.map(([c]) => c);
    const last = names[names.length - 1];
    const first = names[0];
    assert.equal(__go(ctx, ['--columns', last]).out, __render(rows, 'text', false, [last]));
    assert.equal(__go(ctx, ['--columns', [last, first].join(',')]).out, __render(rows, 'text', false, [last, first]));
    assert.equal(__go(ctx, ['--columns', names.join(',')]).out, __render(rows));
    assert.equal(__go(ctx, ['--columns', first, '--format', 'csv', '--header']).out, __render(rows, 'csv', true, [first]));
    assert.equal(__go(ctx, ['--columns', [last, first].join(','), '--format', 'json']).out, __render(rows, 'json', false, [last, first]));
    assert.equal(__go(ctx, ['--columns', last, '--sort', first, '--desc', '--limit', '2']).out, __render(__sort(rows, first, true).slice(0, 2), 'text', false, [last]));
    for (const bad of [['--columns', 'nope'], ['--columns', ''], ['--columns', `${first},${first}`], ['--columns', `${first},,${last}`], ['--columns']]) {
      const r = __go(ctx, bad);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '');
    }
  }],
  ['duplicates: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, `${Math.min(2, rows.length)}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, `${rows.length - 1}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, `{\n  "count": ${rows.length}\n}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\n');
    assert.equal(ctx.cli(['duplicates', ctx.file(''), ...__BASE, '--count']).out, '0\n');
  }],
  ['duplicates: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['duplicates', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['duplicates: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ["--min","1"], ["--min","x"]];
    for (const bad of bads) {
      const r = ctx.cli(['duplicates', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['duplicates']).code, 2);
    assert.equal(ctx.cli(['duplicates', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['duplicates', f, f, ...__BASE]).code, 2);
  }],
  ['duplicates: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['duplicates', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['duplicates', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['duplicates', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['duplicates', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(`^line ${__FX.length + 1}: bad-json$`, 'm'));
    const s = ctx.cli(['duplicates', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['duplicates', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, 0);
  }],
  ['duplicates: --min', async (ctx) => {
    assert.deepEqual((await __base(ctx)).map((r) => [r.id, r.count, r.lines]), [['a', 4, '2;4;6;9'], ['b', 2, '1;5'], ['c', 2, '3;8']]);
    assert.equal(__go(ctx, ['--min', '3']).out, __render(await __base(ctx, { min: 3 })));
    assert.deepEqual((await __base(ctx, { min: 3 })).map((r) => r.id), ['a']);
    assert.equal(__go(ctx, ['--min', '5']).out, '');
    assert.equal(__go(ctx, ['--min=2']).out, __render(await __base(ctx)));
  }],
]);

import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';
import { line as __line } from '../lib/h.mjs';

const M = 'src/agg/rate.js';
const mk = (id, time, counts = {}, ln = 1) => ev(id, time, 'k', counts, ln);
const E = [
  mk('a', '2026-03-01T10:00:00Z', { n: 60 }, 1),
  mk('b', '2026-03-01T10:00:30Z', { n: 60 }, 2),
  mk('c', '2026-03-01T10:01:00Z', { n: 30 }, 3),
  mk('d', '2026-03-01T10:02:30Z', { n: 60, other: 5 }, 4),
];
const K = (s) => `2026-03-01T${s}Z`;
const __FX = [["a","2026-03-01T10:00:00Z","x",{"n":60}],["b","2026-03-01T10:00:30Z","x",{"n":60}],["c","2026-03-01T10:01:00Z","x",{"n":30}],["d","2026-03-01T10:02:30Z","x",{"n":60,"other":5}],["e","2026-03-01T11:00:00Z","x",{"n":6}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __COLS = [["key","str"],["rate","num"],["total","num"]];
const __BASE = ["--by","n"];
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
  const m = await ctx.imp('src/agg/rate.js');
  const unit = o.unit ?? 'minute';
  const list = o.peak ? [m.peakRate(events, o.by ?? 'n', unit)].filter(Boolean) : m.ratesBy(events, o.by ?? 'n', unit);
  return list.map((r) => ({ key: r.key, rate: r.rate, total: r.total }));
};
const __base = async (ctx, o = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  return __rows(ctx, parseLog(__LOG).events, o);
};
const __go = (ctx, extra, input) => ctx.cli(['rates', ctx.file(__LOG), ...__BASE, ...extra], input);
await runCases('C3.works', [
  ['rateOf', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.rateOf(E, 'n'), { rate: 1.4, spanMs: 150000, total: 210 });
    assert.deepEqual(m.rateOf(E, 'other'), { rate: 0.033, spanMs: 150000, total: 5 });
    assert.deepEqual(m.rateOf(E, 'nothing'), { rate: 0, spanMs: 150000, total: 0 });
    assert.deepEqual(m.rateOf([E[0]], 'n'), { rate: 0, spanMs: 0, total: 60 });
    assert.deepEqual(m.rateOf([], 'n'), { rate: 0, spanMs: 0, total: 0 });
    assert.deepEqual(m.rateOf([E[3], E[0]], 'n'), { rate: 0.8, spanMs: 150000, total: 120 });
    assert.deepEqual(m.rateOf([E[0], E[0]], 'n'), { rate: 0, spanMs: 0, total: 120 });
  }],
  ['rateOf: errors and key order', async (ctx) => {
    const m = await ctx.imp(M);
    for (const n of ['', 5, undefined]) assert.throws(() => m.rateOf(E, n), TypeError);
    for (const bad of [null, 'x', undefined, {}]) assert.throws(() => m.rateOf(bad, 'n'), TypeError);
  }],
  ['ratesBy minute', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.ratesBy(E, 'n', 'minute'), [{ key: K('10:00:00'), rate: 2, total: 120 }, { key: K('10:01:00'), rate: 0.5, total: 30 }, { key: K('10:02:00'), rate: 1, total: 60 }]);
    assert.deepEqual(m.ratesBy(E, 'other', 'minute'), [{ key: K('10:00:00'), rate: 0, total: 0 }, { key: K('10:01:00'), rate: 0, total: 0 }, { key: K('10:02:00'), rate: 0.0833, total: 5 }]);
  }],
  ['ratesBy hour and day, empty, errors', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.ratesBy(E, 'n', 'hour'), [{ key: K('10:00:00'), rate: 0.0583, total: 210 }]);
    assert.deepEqual(m.ratesBy(E, 'n', 'day'), [{ key: '2026-03-01T00:00:00Z', rate: 0.0024, total: 210 }]);
    assert.deepEqual(m.ratesBy([], 'n', 'hour'), []);
    for (const u of ['week', '', undefined, 'toString']) assert.throws(() => m.ratesBy(E, 'n', u), RangeError, String(u));
    assert.throws(() => m.ratesBy([], 'n', 'week'), RangeError);
    assert.throws(() => m.ratesBy(E, '', 'hour'), TypeError);
  }],
  ['peakRate', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.peakRate(E, 'n', 'minute'), { key: K('10:00:00'), rate: 2, total: 120 });
    assert.deepEqual(m.peakRate(E.slice(2), 'n', 'minute'), { key: K('10:02:00'), rate: 1, total: 60 });
    assert.equal(m.peakRate([], 'n', 'minute'), null);
    const tie = [mk('x', '2026-03-01T10:05:00Z', { n: 60 }), mk('y', '2026-03-01T10:03:00Z', { n: 60 })];
    assert.equal(m.peakRate(tie, 'n', 'minute').key, K('10:03:00'));
    assert.equal(m.peakRate(E, 'nothing', 'minute').key, K('10:00:00'));
    assert.throws(() => m.peakRate(E, 'n', 'week'), RangeError);
  }],
  ['trend', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.trend(E, 'n', 'minute'), [{ change: 'down', key: K('10:01:00') }, { change: 'up', key: K('10:02:00') }]);
    assert.deepEqual(m.trend(E, 'nothing', 'minute'), [{ change: 'same', key: K('10:01:00') }, { change: 'same', key: K('10:02:00') }]);
    assert.deepEqual(m.trend(E.slice(0, 1), 'n', 'minute'), []);
    assert.deepEqual(m.trend([], 'n', 'minute'), []);
    const gap = [mk('x', '2026-03-01T10:00:00Z', { n: 60 }), mk('y', '2026-03-01T10:09:00Z', { n: 60 })];
    assert.deepEqual(m.trend(gap, 'n', 'minute'), [{ change: 'same', key: K('10:09:00') }]);
    assert.throws(() => m.trend(E, 'n', 'week'), RangeError);
  }],
  ['ewma', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.ewma(E, 'n', 'minute', 0.5), [{ key: K('10:00:00'), value: 2 }, { key: K('10:01:00'), value: 1.25 }, { key: K('10:02:00'), value: 1.125 }]);
    assert.deepEqual(m.ewma(E, 'n', 'minute', 1).map((x) => x.value), [2, 0.5, 1]);
    assert.deepEqual(m.ewma(E, 'n', 'minute', 0.25).map((x) => x.value), [2, 1.625, 1.4688]);
    assert.deepEqual(m.ewma([], 'n', 'minute', 0.5), []);
    assert.deepEqual(m.ewma(E, 'n', 'hour', 0.5), [{ key: K('10:00:00'), value: 0.0583 }]);
  }],
  ['ewma uses the unrounded rates; bad alpha', async (ctx) => {
    const m = await ctx.imp(M);
    const L = [mk('a', '2026-03-01T10:00:00Z', { n: 1 }), mk('b', '2026-03-01T10:01:00Z', { n: 1 })];
    assert.deepEqual(m.ewma(L, 'n', 'minute', 0.5).map((x) => x.value), [0.0167, 0.0167]);
    const L2 = [mk('a', '2026-03-01T10:00:00Z', { n: 1 }), mk('b', '2026-03-01T10:01:00Z', { n: 4 }), mk('c', '2026-03-01T10:02:00Z', { n: 1 })];
    assert.deepEqual(m.ewma(L2, 'n', 'minute', 0.5).map((x) => x.value), [0.0167, 0.0417, 0.0292]);
    for (const a of [0, -0.5, 1.5, NaN, Infinity]) assert.throws(() => m.ewma(E, 'n', 'minute', a), RangeError, String(a));
    for (const a of ['0.5', undefined, null]) assert.throws(() => m.ewma(E, 'n', 'minute', a), TypeError, String(a));
  }],
  ['arguments not changed, keys in order', async (ctx) => {
    const m = await ctx.imp(M);
    const copy = JSON.stringify(E);
    m.ratesBy(E, 'n', 'minute');
    m.trend(E, 'n', 'minute');
    m.ewma(E, 'n', 'minute', 0.5);
    assert.equal(JSON.stringify(E), copy);
    const sorted = (o) => JSON.stringify(Object.keys(o)) === JSON.stringify([...Object.keys(o)].sort());
    assert.ok(sorted(m.ratesBy(E, 'n', 'minute')[0]) && sorted(m.trend(E, 'n', 'minute')[0]) && sorted(m.ewma(E, 'n', 'minute', 0.5)[0]));
  }],
  ['rates: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['rates: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['rates: --offset and --limit', async (ctx) => {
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
  ['rates: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['rates: --columns', async (ctx) => {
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
  ['rates: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, `${Math.min(2, rows.length)}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, `${rows.length - 1}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, `{\n  "count": ${rows.length}\n}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\n');
    assert.equal(ctx.cli(['rates', ctx.file(''), ...__BASE, '--count']).out, '0\n');
  }],
  ['rates: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['rates', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['rates: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ["--by",""], ["--unit","week"]];
    for (const bad of bads) {
      const r = ctx.cli(['rates', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['rates']).code, 2);
    assert.equal(ctx.cli(['rates', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['rates', f, f, ...__BASE]).code, 2);
  }],
  ['rates: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['rates', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['rates', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['rates', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['rates', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(`^line ${__FX.length + 1}: bad-json$`, 'm'));
    const s = ctx.cli(['rates', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['rates', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, 0);
  }],
  ['rates: --by, --unit and --peak', async (ctx) => {
    assert.equal((await __base(ctx)).length, 4);
    assert.deepEqual((await __base(ctx)).map((r) => r.rate), [2, 0.5, 1, 0.1]);
    assert.equal(__go(ctx, ['--unit', 'hour']).out, __render(await __base(ctx, { unit: 'hour' })));
    assert.equal((await __base(ctx, { unit: 'hour' })).length, 2);
    assert.equal(__go(ctx, ['--peak']).out, __render(await __base(ctx, { peak: true })));
    assert.deepEqual((await __base(ctx, { peak: true })).map((r) => r.total), [120]);
    assert.equal(ctx.cli(['rates', ctx.file(__LOG), '--by', 'nothing', '--peak']).out, __render(await __base(ctx, { by: 'nothing', peak: true })));
    assert.equal(ctx.cli(['rates', ctx.file(__LOG)]).code, 2);
    assert.equal(ctx.cli(['rates', ctx.file(__LOG), '--unit', 'hour']).code, 2);
  }],
]);

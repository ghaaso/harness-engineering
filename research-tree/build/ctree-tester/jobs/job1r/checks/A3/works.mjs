import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';
import { line as __line } from '../lib/h.mjs';

const M = 'src/agg/per-bucket.js';
const mk = (id, time, counts = {}, ln = 1) => ev(id, time, 'k', counts, ln);
const E = [
  mk('a', '2026-03-01T10:00:10Z', { n: 2 }, 1),
  mk('b', '2026-03-01T10:00:50Z', { n: 3 }, 2),
  mk('c', '2026-03-01T10:02:05Z', { m: 4, n: 1 }, 3),
  mk('d', '2026-03-01T10:02:30Z', { n: 5 }, 4),
  mk('e', '2026-03-01T10:05:00Z', { m: 1, n: 0 }, 5),
  mk('f', '2026-03-01T11:00:00Z', { n: 7 }, 6),
  mk('g', '2026-03-02T09:30:00Z', { n: 4 }, 7),
];
const K = (s) => `2026-${s}Z`;
const bucket = (count, counts, key) => ({ count, counts, key });
const MIN = [
  bucket(2, { n: 5 }, K('03-01T10:00:00')), bucket(2, { m: 4, n: 6 }, K('03-01T10:02:00')), bucket(1, { m: 1, n: 0 }, K('03-01T10:05:00')),
  bucket(1, { n: 7 }, K('03-01T11:00:00')), bucket(1, { n: 4 }, K('03-02T09:30:00')),
];
const __FX = [["a","2026-03-01T10:00:10Z","k",{"n":2}],["b","2026-03-01T10:00:50Z","k",{"n":3}],["c","2026-03-01T10:02:05Z","k",{"m":4,"n":1}],["d","2026-03-01T10:02:30Z","k",{"n":5}],["e","2026-03-01T10:05:00Z","k",{}],["f","2026-03-01T11:00:00Z","k",{"n":7}],["g","2026-03-02T09:30:00Z","k",{"n":4}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __COLS = [["key","str"],["count","num"]];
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
  const m = await ctx.imp('src/agg/per-bucket.js');
  const unit = o.unit ?? 'hour';
  let list = m.perBucket(events, unit);
  if (o.fill) list = m.fillGaps(list, unit);
  if (o.busiest) {
    const best = m.busiest(list);
    list = best ? [best] : [];
  }
  return list.map((b) => ({ count: b.count, key: b.key }));
};
const __base = async (ctx, o = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  return __rows(ctx, parseLog(__LOG).events, o);
};
const __go = (ctx, extra, input) => ctx.cli(['buckets', ctx.file(__LOG), ...__BASE, ...extra], input);
await runCases('A3.works', [
  ['perBucket by minute', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.perBucket(E, 'minute'), MIN);
    assert.deepEqual(m.perBucket([E[3], E[0], E[2]], 'minute').map((b) => b.key), [K('03-01T10:00:00'), K('03-01T10:02:00')]);
  }],
  ['perBucket by hour and day, empty input', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.perBucket(E, 'hour'), [bucket(5, { m: 5, n: 11 }, K('03-01T10:00:00')), bucket(1, { n: 7 }, K('03-01T11:00:00')), bucket(1, { n: 4 }, K('03-02T09:00:00'))]);
    assert.deepEqual(m.perBucket(E, 'day'), [bucket(6, { m: 5, n: 18 }, K('03-01T00:00:00')), bucket(1, { n: 4 }, K('03-02T00:00:00'))]);
    assert.deepEqual(m.perBucket([], 'day'), []);
  }],
  ['perBucket: bad arguments, nothing changed', async (ctx) => {
    const m = await ctx.imp(M);
    for (const u of ['week', '', undefined, 'toString']) assert.throws(() => m.perBucket(E, u), RangeError, String(u));
    assert.throws(() => m.perBucket([], 'week'), RangeError);
    for (const bad of [null, undefined, 'x', {}]) assert.throws(() => m.perBucket(bad, 'day'), TypeError);
    const copy = JSON.stringify(E);
    m.perBucket(E, 'hour');
    assert.equal(JSON.stringify(E), copy);
  }],
  ['fillGaps', async (ctx) => {
    const m = await ctx.imp(M);
    const f = m.fillGaps(MIN.slice(0, 3), 'minute');
    assert.deepEqual(f.map((b) => b.key), ['10:00', '10:01', '10:02', '10:03', '10:04', '10:05'].map((s) => K(`03-01T${s}:00`)));
    assert.deepEqual(f.map((b) => b.count), [2, 0, 2, 0, 0, 1]);
    assert.deepEqual(f[1], bucket(0, {}, K('03-01T10:01:00')));
    assert.equal(f[0], MIN[0]);
    const h = m.fillGaps(m.perBucket(E, 'hour'), 'hour');
    assert.equal(h.length, 24);
    assert.equal(h[23].key, K('03-02T09:00:00'));
    assert.deepEqual(m.fillGaps(m.perBucket(E, 'day'), 'day').map((b) => b.count), [6, 1]);
  }],
  ['fillGaps: edges and errors', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.fillGaps([], 'hour'), []);
    assert.deepEqual(m.fillGaps([MIN[0]], 'minute'), [MIN[0]]);
    assert.deepEqual(m.fillGaps([MIN[1], MIN[0]], 'minute').map((b) => b.count), [2, 0, 2]);
    assert.throws(() => m.fillGaps(MIN, 'week'), RangeError);
    assert.throws(() => m.fillGaps([], 'week'), RangeError);
    assert.throws(() => m.fillGaps(null, 'day'), TypeError);
  }],
  ['busiest', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.busiest(MIN), MIN[0]);
    assert.equal(m.busiest([MIN[2], MIN[3]]), MIN[2]);
    assert.equal(m.busiest([MIN[3], MIN[2]]), MIN[2]);
    assert.equal(m.busiest([bucket(1, {}, 'b'), bucket(3, {}, 'a'), bucket(3, {}, 'c')]).key, 'a');
    assert.equal(m.busiest([]), null);
    assert.throws(() => m.busiest('x'), TypeError);
  }],
  ['movingSum', async (ctx) => {
    const m = await ctx.imp(M);
    const B = [bucket(1, { n: 1 }, 'a'), bucket(4, { n: 0, m: 2 }, 'b'), bucket(2, { n: 5 }, 'c'), bucket(0, {}, 'd'), bucket(3, { n: 2 }, 'e')];
    assert.deepEqual(m.movingSum(B, 1), [{ key: 'a', sum: 1 }, { key: 'b', sum: 4 }, { key: 'c', sum: 2 }, { key: 'd', sum: 0 }, { key: 'e', sum: 3 }]);
    assert.deepEqual(m.movingSum(B, 2).map((x) => x.sum), [1, 5, 6, 2, 3]);
    assert.deepEqual(m.movingSum(B, 3).map((x) => x.sum), [1, 5, 7, 6, 5]);
    assert.deepEqual(m.movingSum(B, 9).map((x) => x.sum), [1, 5, 7, 7, 10]);
    assert.deepEqual(m.movingSum(B, 2, 'n').map((x) => x.sum), [1, 1, 5, 5, 2]);
    assert.deepEqual(m.movingSum(B, 2, 'm').map((x) => x.sum), [0, 2, 2, 0, 0]);
    assert.deepEqual(m.movingSum([], 2), []);
  }],
  ['movingSum and peakWindow: bad sizes', async (ctx) => {
    const m = await ctx.imp(M);
    for (const s of [0, -1, 1.5, '2', undefined, NaN]) {
      assert.throws(() => m.movingSum(MIN, s), RangeError, String(s));
      assert.throws(() => m.peakWindow(MIN, s), RangeError, String(s));
    }
    assert.throws(() => m.movingSum(null, 1), TypeError);
    assert.throws(() => m.peakWindow(null, 1), TypeError);
  }],
  ['peakWindow', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.peakWindow(MIN, 1), { count: 2, from: MIN[0].key, to: MIN[0].key });
    assert.deepEqual(m.peakWindow(MIN, 2), { count: 4, from: MIN[0].key, to: MIN[1].key });
    assert.deepEqual(m.peakWindow(MIN, 3), { count: 5, from: MIN[0].key, to: MIN[2].key });
    assert.deepEqual(m.peakWindow(MIN, 5), { count: 7, from: MIN[0].key, to: MIN[4].key });
    assert.deepEqual(m.peakWindow(MIN, 50), { count: 7, from: MIN[0].key, to: MIN[4].key });
    const B = [bucket(1, {}, 'a'), bucket(1, {}, 'b'), bucket(5, {}, 'c'), bucket(0, {}, 'd'), bucket(1, {}, 'e'), bucket(5, {}, 'f')];
    assert.deepEqual(m.peakWindow(B, 2), { count: 6, from: 'b', to: 'c' });
    assert.deepEqual(m.peakWindow(B, 3), { count: 7, from: 'a', to: 'c' });
    assert.deepEqual(m.peakWindow([], 2), null);
  }],
  ['results: keys in order, arguments not changed', async (ctx) => {
    const m = await ctx.imp(M);
    const copy = JSON.stringify(MIN);
    m.fillGaps(MIN, 'minute');
    m.movingSum(MIN, 2);
    m.peakWindow(MIN, 2);
    m.busiest(MIN);
    assert.equal(JSON.stringify(MIN), copy);
    const sorted = (o) => JSON.stringify(Object.keys(o)) === JSON.stringify([...Object.keys(o)].sort());
    assert.ok(sorted(m.perBucket(E, 'day')[0]) && sorted(m.movingSum(MIN, 2)[0]) && sorted(m.peakWindow(MIN, 2)) && sorted(m.fillGaps(MIN, 'minute')[1]));
  }],
  ['buckets: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['buckets: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['buckets: --offset and --limit', async (ctx) => {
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
  ['buckets: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['buckets: --columns', async (ctx) => {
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
  ['buckets: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, `${Math.min(2, rows.length)}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, `${rows.length - 1}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, `{\n  "count": ${rows.length}\n}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\n');
    assert.equal(ctx.cli(['buckets', ctx.file(''), ...__BASE, '--count']).out, '0\n');
  }],
  ['buckets: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['buckets', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['buckets: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ["--unit","week"], ["--unit"]];
    for (const bad of bads) {
      const r = ctx.cli(['buckets', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['buckets']).code, 2);
    assert.equal(ctx.cli(['buckets', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['buckets', f, f, ...__BASE]).code, 2);
  }],
  ['buckets: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['buckets', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['buckets', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['buckets', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['buckets', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(`^line ${__FX.length + 1}: bad-json$`, 'm'));
    const s = ctx.cli(['buckets', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['buckets', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, 0);
  }],
  ['buckets: --unit, --fill and --busiest', async (ctx) => {
    assert.equal((await __base(ctx)).length, 3);
    assert.equal((await __base(ctx, { unit: 'minute' })).length, 5);
    assert.equal((await __base(ctx, { fill: true, unit: 'minute' })).length, 1411);
    assert.equal((await __base(ctx, { fill: true, unit: 'hour' })).length, 24);
    assert.equal(__go(ctx, ['--unit', 'minute']).out, __render(await __base(ctx, { unit: 'minute' })));
    assert.equal(__go(ctx, ['--unit', 'minute', '--fill']).out, __render(await __base(ctx, { fill: true, unit: 'minute' })));
    assert.equal(__go(ctx, ['--unit', 'day']).out, __render(await __base(ctx, { unit: 'day' })));
    assert.equal(__go(ctx, ['--busiest']).out, __render(await __base(ctx, { busiest: true })));
    assert.deepEqual((await __base(ctx, { busiest: true, unit: 'minute', fill: true })).map((r) => r.count), [2]);
    assert.equal(__go(ctx, ['--busiest', '--unit', 'minute', '--fill']).out, __render(await __base(ctx, { busiest: true, fill: true, unit: 'minute' })));
  }],
]);

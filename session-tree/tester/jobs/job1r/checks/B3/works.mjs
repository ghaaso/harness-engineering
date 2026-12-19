import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';
import { line as __line } from '../lib/h.mjs';

const M = 'src/agg/top.js';
const E = [
  ev('e1', '2026-03-01T10:00:00Z', 'deploy', { failed: 1, files: 12 }, 1),
  ev('e2', '2026-03-01T10:00:30Z', 'build', { cached: 5, targets: 8 }, 2),
  ev('e3', '2026-03-01T10:01:10Z', 'request', { calls: 40, errors: 2 }, 3),
  ev('e4', '2026-03-01T10:02:00Z', 'deploy', { files: 12 }, 4),
  ev('e5', '2026-03-01T10:02:00Z', 'build', { files: 12, targets: 3 }, 5),
  ev('e6', '2026-03-01T10:04:00Z', 'request', { calls: 1, files: 2 }, 6),
  ev('e0', '2026-03-01T10:00:00Z', 'deploy', { files: 12 }, 7),
];
const __FX = [["e1","2026-03-01T10:00:00Z","deploy",{"failed":1,"files":12}],["e2","2026-03-01T10:00:30Z","build",{"cached":5,"targets":8}],["e3","2026-03-01T10:01:10Z","request",{"calls":40,"errors":2}],["e4","2026-03-01T10:02:00Z","deploy",{"files":12}],["e5","2026-03-01T10:02:00Z","build",{"files":12,"targets":3}],["e6","2026-03-01T10:04:00Z","request",{"calls":1,"files":2}],["e0","2026-03-01T10:00:00Z","deploy",{"files":12}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __COLS = [["rank","num"],["id","str"],["value","num"]];
const __BASE = ["--by","files"];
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
  const m = await ctx.imp('src/agg/top.js');
  return m.topBy(events, o.by ?? 'files', { limit: o.top }).map((r) => ({ id: r.id, rank: r.rank, value: r.value }));
};
const __base = async (ctx, o = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  return __rows(ctx, parseLog(__LOG).events, o);
};
const __go = (ctx, extra, input) => ctx.cli(['ranking', ctx.file(__LOG), ...__BASE, ...extra], input);
await runCases('B3.works', [
  ['topBy: order, ties, only above zero', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.topBy(E, 'files'), [{ id: 'e0', rank: 1, value: 12 }, { id: 'e1', rank: 2, value: 12 }, { id: 'e4', rank: 3, value: 12 }, { id: 'e5', rank: 4, value: 12 }, { id: 'e6', rank: 5, value: 2 }]);
    assert.deepEqual(m.topBy(E, 'calls'), [{ id: 'e3', rank: 1, value: 40 }, { id: 'e6', rank: 2, value: 1 }]);
    assert.deepEqual(m.topBy(E, 'nothing'), []);
    assert.deepEqual(m.topBy([], 'files'), []);
  }],
  ['topBy: limit', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.topBy(E, 'files', { limit: 2 }).map((r) => r.id), ['e0', 'e1']);
    assert.equal(m.topBy(E, 'files', { limit: 100 }).length, 5);
    assert.equal(m.topBy(E, 'files', {}).length, 5);
    assert.equal(m.topBy(E, 'files', { limit: undefined }).length, 5);
    const many = Array.from({ length: 15 }, (_, i) => ev(`z${String(i).padStart(2, '0')}`, '2026-03-01T10:00:00Z', 'k', { n: 1 }));
    assert.equal(m.topBy(many, 'n').length, 10);
    assert.equal(m.topBy(many, 'n').at(-1).rank, 10);
    for (const l of [0, -1, 1.5, '3', null, NaN]) assert.throws(() => m.topBy(E, 'files', { limit: l }), RangeError, String(l));
  }],
  ['topBy and the others: argument errors', async (ctx) => {
    const m = await ctx.imp(M);
    for (const n of ['', 5, undefined, null]) {
      assert.throws(() => m.topBy(E, n), TypeError);
      assert.throws(() => m.shares(E, n), TypeError);
      assert.throws(() => m.rankOf(E, n, 'e1'), TypeError);
      assert.throws(() => m.histogram(E, n, 5), TypeError);
    }
    for (const bad of [null, undefined, 'x', {}]) {
      assert.throws(() => m.topBy(bad, 'files'), TypeError);
      assert.throws(() => m.topKinds(bad), TypeError);
      assert.throws(() => m.shares(bad, 'files'), TypeError);
      assert.throws(() => m.rankOf(bad, 'files', 'a'), TypeError);
      assert.throws(() => m.histogram(bad, 'files', 5), TypeError);
    }
  }],
  ['topKinds', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.topKinds(E), [{ count: 3, kind: 'deploy' }, { count: 2, kind: 'build' }, { count: 2, kind: 'request' }]);
    assert.deepEqual(m.topKinds(E, { limit: 2 }), [{ count: 3, kind: 'deploy' }, { count: 2, kind: 'build' }]);
    assert.deepEqual(m.topKinds([]), []);
    assert.deepEqual(m.topKinds([ev('a', '2026-03-01T10:00:00Z', 'b'), ev('b', '2026-03-01T10:00:00Z', 'B'), ev('c', '2026-03-01T10:00:00Z', 'a')]).map((k) => k.kind), ['B', 'a', 'b']);
    for (const l of [0, 1.5, 'x']) assert.throws(() => m.topKinds(E, { limit: l }), RangeError);
  }],
  ['shares', async (ctx) => {
    const m = await ctx.imp(M);
    const s = m.shares(E, 'files');
    assert.deepEqual(s, { build: 0.24, deploy: 0.72, request: 0.04 });
    assert.deepEqual(Object.keys(s), ['build', 'deploy', 'request']);
    assert.deepEqual(m.shares(E, 'calls'), { request: 1 });
    assert.deepEqual(m.shares(E, 'nothing'), {});
    assert.deepEqual(m.shares([], 'files'), {});
    assert.deepEqual(m.shares(E, 'failed'), { deploy: 1 });
    assert.deepEqual(m.shares([ev('a', '2026-03-01T10:00:00Z', 'x', { n: 1 }), ev('b', '2026-03-01T10:00:00Z', 'y', { n: 2 }), ev('c', '2026-03-01T10:00:00Z', 'z', {})], 'n'), { x: 0.333, y: 0.667 });
  }],
  ['rankOf', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.rankOf(E, 'files', 'e0'), 1);
    assert.equal(m.rankOf(E, 'files', 'e5'), 4);
    assert.equal(m.rankOf(E, 'files', 'e6'), 5);
    assert.equal(m.rankOf(E, 'files', 'e2'), null);
    assert.equal(m.rankOf(E, 'files', 'zzz'), null);
    assert.equal(m.rankOf([], 'files', 'e1'), null);
    assert.equal(m.rankOf(E, 'calls', 'e3'), 1);
    const dup = [ev('d', '2026-03-01T10:00:00Z', 'k', { n: 1 }), ev('d', '2026-03-01T10:00:01Z', 'k', { n: 9 })];
    assert.equal(m.rankOf(dup, 'n', 'd'), 1);
  }],
  ['histogram', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.histogram(E, 'files', 5), [{ count: 3, from: 0, to: 5 }, { count: 4, from: 10, to: 15 }]);
    assert.deepEqual(m.histogram(E, 'files', 12), [{ count: 3, from: 0, to: 12 }, { count: 4, from: 12, to: 24 }]);
    assert.deepEqual(m.histogram(E, 'calls', 10), [{ count: 6, from: 0, to: 10 }, { count: 1, from: 40, to: 50 }]);
    assert.deepEqual(m.histogram(E, 'files', 1).map((h) => h.from), [0, 2, 12]);
    assert.deepEqual(m.histogram([], 'files', 5), []);
    for (const w of [0, -2, 1.5, '5', undefined]) assert.throws(() => m.histogram(E, 'files', w), RangeError, String(w));
  }],
  ['arguments not changed, keys in order', async (ctx) => {
    const m = await ctx.imp(M);
    const copy = JSON.stringify(E);
    m.topBy(E, 'files');
    m.shares(E, 'files');
    m.histogram(E, 'files', 5);
    assert.equal(JSON.stringify(E), copy);
    const sorted = (o) => JSON.stringify(Object.keys(o)) === JSON.stringify([...Object.keys(o)].sort());
    assert.ok(sorted(m.topBy(E, 'files')[0]) && sorted(m.topKinds(E)[0]) && sorted(m.histogram(E, 'files', 5)[0]));
  }],
  ['ties and the order of equal values', async (ctx) => {
    const m = await ctx.imp(M);
    const L = [ev('b', '2026-03-01T10:00:05Z', 'k', { n: 3 }), ev('a', '2026-03-01T10:00:05Z', 'k', { n: 3 }), ev('c', '2026-03-01T10:00:01Z', 'k', { n: 3 }), ev('A', '2026-03-01T10:00:09Z', 'k', { n: 3 })];
    assert.deepEqual(m.topBy(L, 'n').map((r) => r.id), ['c', 'a', 'b', 'A']);
    assert.equal(m.rankOf(L, 'n', 'b'), 3);
  }],
  ['ranking: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['ranking: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['ranking: --offset and --limit', async (ctx) => {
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
  ['ranking: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['ranking: --columns', async (ctx) => {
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
  ['ranking: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, `${Math.min(2, rows.length)}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, `${rows.length - 1}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, `{\n  "count": ${rows.length}\n}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\n');
    assert.equal(ctx.cli(['ranking', ctx.file(''), ...__BASE, '--count']).out, '0\n');
  }],
  ['ranking: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['ranking', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['ranking: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ["--by",""], ["--top","0"]];
    for (const bad of bads) {
      const r = ctx.cli(['ranking', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['ranking']).code, 2);
    assert.equal(ctx.cli(['ranking', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['ranking', f, f, ...__BASE]).code, 2);
  }],
  ['ranking: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['ranking', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['ranking', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['ranking', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['ranking', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(`^line ${__FX.length + 1}: bad-json$`, 'm'));
    const s = ctx.cli(['ranking', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['ranking', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, 0);
  }],
  ['ranking: --by and --top', async (ctx) => {
    assert.deepEqual((await __base(ctx)).map((r) => r.id), ['e0', 'e1', 'e4', 'e5', 'e6']);
    assert.equal(__go(ctx, ['--top', '2']).out, __render(await __base(ctx, { top: 2 })));
    assert.deepEqual((await __base(ctx, { top: 2 })).length, 2);
    assert.equal(ctx.cli(['ranking', ctx.file(__LOG), '--by', 'calls']).out, __render(await __base(ctx, { by: 'calls' })));
    assert.equal(ctx.cli(['ranking', ctx.file(__LOG), '--by', 'nothing']).out, '');
    assert.equal(ctx.cli(['ranking', ctx.file(__LOG), '--top', '2']).code, 2);
    assert.equal(ctx.cli(['ranking', ctx.file(__LOG), '--by']).code, 2);
  }],
]);

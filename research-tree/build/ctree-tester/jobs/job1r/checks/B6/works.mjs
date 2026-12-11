import assert from 'node:assert/strict';
import { runCases, line } from '../lib/h.mjs';
import { line as __line } from '../lib/h.mjs';

const E = [
  ['c', '2026-03-01T10:00:10Z', 'build', { targets: 8 }],
  ['b', '2026-03-01T10:00:10Z', 'deploy', { files: 5 }],
  ['a', '2026-03-01T10:01:00Z', 'build', { cached: 3, targets: 3 }],
  ['d', '2026-03-01T10:00:05Z', 'request', { calls: 40 }],
  ['e', '2026-03-01T10:05:00Z', 'build', { targets: 12 }],
];
const row = (id, time, kind) => `${id}\t2026-03-01T${time}Z\t${kind}\n`;
const ALL = row('d', '10:00:05', 'request') + row('b', '10:00:10', 'deploy') + row('c', '10:00:10', 'build') + row('a', '10:01:00', 'build') + row('e', '10:05:00', 'build');
const json = (rows) => `${JSON.stringify(rows, null, 2)}\n`;
const LOG = E.map(([id, time, kind, counts]) => line(id, time, kind, counts)).join('\n') + '\n';
const file = (ctx) => ctx.file(LOG);
const __FX = [["e1","2026-03-01T10:00:00Z","deploy",{"files":12}],["e2","2026-03-01T10:00:30Z","build",{"targets":8}],["e3","2026-03-01T10:01:10Z","request",{"files":3}],["e4","2026-03-01T10:02:00Z","deploy",{"files":12}],["e5","2026-03-01T10:02:00Z","build",{"files":25}],["e6","2026-03-01T10:04:00Z","request",{"files":2}],["e0","2026-03-01T10:00:00Z","deploy",{"files":40}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __COLS = [["from","num"],["to","num"],["count","num"]];
const __BASE = ["--by","files","--width","10"];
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
  return m.histogram(events, o.by ?? 'files', o.width ?? 10).map((r) => ({ count: r.count, from: r.from, to: r.to }));
};
const __base = async (ctx, o = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  return __rows(ctx, parseLog(__LOG).events, o);
};
const __go = (ctx, extra, input) => ctx.cli(['histogram', ctx.file(__LOG), ...__BASE, ...extra], input);
await runCases('B6.works', [
  ['ids: by time, ties by id', async (ctx) => {
    const r = ctx.cli(['ids', file(ctx)]);
    assert.equal(r.code, 0);
    assert.equal(r.out, ALL);
    assert.equal(r.err, '');
  }],
  ['ids: options either side, standard input', async (ctx) => {
    const f = file(ctx);
    const want = row('c', '10:00:10', 'build') + row('a', '10:01:00', 'build') + row('e', '10:05:00', 'build');
    assert.equal(ctx.cli(['ids', f, '--kind', 'build']).out, want);
    assert.equal(ctx.cli(['ids', '--kind', 'build', f]).out, want);
    assert.equal(ctx.cli(['ids', '--kind=build', f]).out, want);
    assert.equal(ctx.cli(['ids', '-', '--kind', 'build'], LOG).out, want);
  }],
  ['ids --kind is an exact name', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['ids', f, '--kind', 'deploy']).out, row('b', '10:00:10', 'deploy'));
    assert.equal(ctx.cli(['ids', f, '--kind', 'buil']).out, '');
    assert.equal(ctx.cli(['ids', f, '--kind', 'Build']).out, '');
    assert.equal(ctx.cli(['ids', f, '--kind', 'none']).code, 0);
  }],
  ['ids --window', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['ids', f, '--window', '2026-03-01T10:00:10Z..2026-03-01T10:01:00Z']).out, row('b', '10:00:10', 'deploy') + row('c', '10:00:10', 'build'));
    assert.equal(ctx.cli(['ids', f, '--window', '..2026-03-01T10:00:10Z']).out, row('d', '10:00:05', 'request'));
    assert.equal(ctx.cli(['ids', f, '--window', '2026-03-01T10:01:00Z..']).out, row('a', '10:01:00', 'build') + row('e', '10:05:00', 'build'));
    assert.equal(ctx.cli(['ids', f, '--window', '..']).out, ALL);
    assert.equal(ctx.cli(['ids', f, '--window', '2026-03-01T11:00:00Z..']).out, '');
    assert.equal(ctx.cli(['ids', f, '--kind', 'build', '--window', '2026-03-01T10:00:10Z..2026-03-01T10:05:00Z']).out, row('c', '10:00:10', 'build') + row('a', '10:01:00', 'build'));
  }],
  ['ids --top --by', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['ids', f, '--top', '2', '--by', 'targets']).out, '1\te\t12\n2\tc\t8\n');
    assert.equal(ctx.cli(['ids', f, '--top', '10', '--by', 'files']).out, '1\tb\t5\n');
    assert.equal(ctx.cli(['ids', f, '--by', 'targets', '--top', '1']).out, '1\te\t12\n');
    assert.equal(ctx.cli(['ids', f, '--top', '3', '--by', 'targets', '--kind', 'build']).out, '1\te\t12\n2\tc\t8\n3\ta\t3\n');
    assert.equal(ctx.cli(['ids', f, '--top', '3', '--by', 'targets', '--window', '..2026-03-01T10:01:00Z']).out, '1\tc\t8\n');
    assert.equal(ctx.cli(['ids', f, '--top', '3', '--by', 'nothing']).out, '');
  }],
  ['ids --format json', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['ids', f, '--format', 'text']).out, ALL);
    assert.equal(ctx.cli(['ids', f, '--format', 'json', '--window', '..2026-03-01T10:00:10Z']).out, json([{ id: 'd', kind: 'request', time: '2026-03-01T10:00:05Z' }]));
    assert.equal(ctx.cli(['ids', f, '--format', 'json', '--top', '1', '--by', 'targets']).out, json([{ id: 'e', rank: 1, value: 12 }]));
    assert.equal(ctx.cli(['ids', f, '--format', 'json', '--kind', 'none']).out, '[]\n');
    assert.equal(ctx.cli(['ids', f, '--format', 'json']).out, json([{ id: 'd', kind: 'request', time: '2026-03-01T10:00:05Z' }, { id: 'b', kind: 'deploy', time: '2026-03-01T10:00:10Z' }, { id: 'c', kind: 'build', time: '2026-03-01T10:00:10Z' }, { id: 'a', kind: 'build', time: '2026-03-01T10:01:00Z' }, { id: 'e', kind: 'build', time: '2026-03-01T10:05:00Z' }]));
  }],
  ['ids: usage errors write nothing to stdout', async (ctx) => {
    const f = file(ctx);
    for (const bad of [['--top', '2'], ['--by', 'targets'], ['--top', '0', '--by', 'x'], ['--top', 'x', '--by', 'x'], ['--top', '1', '--by', ''], ['--window', 'x'], ['--window', '2026-03-01T10:05:00Z..2026-03-01T10:00:00Z'], ['--window', '2026-03-01T10:05:00Z'], ['--format', 'xml'], ['--kind'], ['--bogus']]) {
      const r = ctx.cli(['ids', f, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['ids']).code, 2);
    assert.equal(ctx.cli(['ids', '/nonexistent/f']).code, 2);
  }],
  ['ids: invalid lines and --strict', async (ctx) => {
    const g = ctx.file(`${LOG}\n{"id":"q"}\n`);
    const r = ctx.cli(['ids', g]);
    assert.equal(r.code, 0);
    assert.equal(r.out, ALL);
    assert.match(r.err, /^line 7: missing-field$/m);
    const s = ctx.cli(['ids', g, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['ids', ctx.file('')]).out, '');
  }],
  ['histogram: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['histogram: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['histogram: --offset and --limit', async (ctx) => {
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
  ['histogram: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['histogram: --columns', async (ctx) => {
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
  ['histogram: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, `${Math.min(2, rows.length)}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, `${rows.length - 1}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, `{\n  "count": ${rows.length}\n}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\n');
    assert.equal(ctx.cli(['histogram', ctx.file(''), ...__BASE, '--count']).out, '0\n');
  }],
  ['histogram: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['histogram', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['histogram: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ["--width","0"], ["--by",""]];
    for (const bad of bads) {
      const r = ctx.cli(['histogram', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['histogram']).code, 2);
    assert.equal(ctx.cli(['histogram', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['histogram', f, f, ...__BASE]).code, 2);
  }],
  ['histogram: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['histogram', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['histogram', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['histogram', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['histogram', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(`^line ${__FX.length + 1}: bad-json$`, 'm'));
    const s = ctx.cli(['histogram', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['histogram', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, 0);
  }],
  ['histogram: --by and --width', async (ctx) => {
    assert.deepEqual((await __base(ctx)).map((r) => [r.from, r.count]), [[0, 3], [10, 2], [20, 1], [40, 1]]);
    assert.equal(ctx.cli(['histogram', ctx.file(__LOG), '--by', 'files', '--width', '5']).out, __render(await __base(ctx, { width: 5 })));
    assert.equal(ctx.cli(['histogram', ctx.file(__LOG), '--by', 'targets', '--width', '4']).out, __render(await __base(ctx, { by: 'targets', width: 4 })));
    assert.equal(ctx.cli(['histogram', ctx.file(__LOG), '--by', 'files']).code, 2);
    assert.equal(ctx.cli(['histogram', ctx.file(__LOG), '--width', '4']).code, 2);
  }],
]);

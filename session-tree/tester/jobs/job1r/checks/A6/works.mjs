import assert from 'node:assert/strict';
import { runCases, line } from '../lib/h.mjs';
import { line as __line } from '../lib/h.mjs';

const E = [
  ['e1', '2026-03-01T10:00:10Z', 'deploy', { files: 3 }],
  ['e2', '2026-03-01T10:00:40Z', 'request', {}],
  ['e3', '2026-03-01T10:01:05Z', 'build', {}],
  ['e4', '2026-03-01T10:01:50Z', 'deploy', {}],
  ['e5', '2026-03-01T10:03:00Z', 'deploy.canary', {}],
  ['e6', '2026-03-01T11:00:00Z', 'build', {}],
  ['e7', '2026-03-01T11:00:30Z', 'build', {}],
];
const text = (rows) => rows.map((r) => `${r.join('\t')}\n`).join('');
const K = (s) => `2026-03-01T${s}Z`;
const json = (rows) => `${JSON.stringify(rows, null, 2)}\n`;
const LOG = E.map(([id, time, kind, counts]) => line(id, time, kind, counts)).join('\n') + '\n';
const file = (ctx) => ctx.file(LOG);
const __FX = [["a","2026-03-01T10:00:10Z","k",{"n":2}],["b","2026-03-01T10:00:50Z","k",{"n":3}],["c","2026-03-01T10:01:05Z","k",{"m":4,"n":1}],["d","2026-03-01T10:03:30Z","k",{"n":5}],["e","2026-03-01T10:03:40Z","k",{"n":0}],["f","2026-03-01T10:04:00Z","k",{"n":7}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __COLS = [["key","str"],["sum","num"]];
const __BASE = ["--size","2"];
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
  return m.movingSum(m.perBucket(events, o.unit ?? 'minute'), o.size ?? 2, o.name).map((r) => ({ key: r.key, sum: r.sum }));
};
const __base = async (ctx, o = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  return __rows(ctx, parseLog(__LOG).events, o);
};
const __go = (ctx, extra, input) => ctx.cli(['windows', ctx.file(__LOG), ...__BASE, ...extra], input);
await runCases('A6.works', [
  ['kinds: counts, highest first, then by name', async (ctx) => {
    const r = ctx.cli(['kinds', file(ctx)]);
    assert.equal(r.code, 0);
    assert.equal(r.out, text([['build', 3], ['deploy', 2], ['deploy.canary', 1], ['request', 1]]));
    assert.equal(r.err, '');
  }],
  ['kinds: options either side of the file, standard input', async (ctx) => {
    const f = file(ctx);
    const want = text([['build', 3], ['deploy', 2]]);
    assert.equal(ctx.cli(['kinds', f, '--min', '2']).out, want);
    assert.equal(ctx.cli(['kinds', '--min', '2', f]).out, want);
    assert.equal(ctx.cli(['kinds', '--min=2', f]).out, want);
    const s = ctx.cli(['kinds', '-', '--min', '2'], LOG);
    assert.equal(s.code, 0);
    assert.equal(s.out, want);
  }],
  ['kinds --min', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['kinds', f, '--min', '1']).out, text([['build', 3], ['deploy', 2], ['deploy.canary', 1], ['request', 1]]));
    assert.equal(ctx.cli(['kinds', f, '--min', '3']).out, text([['build', 3]]));
    const none = ctx.cli(['kinds', f, '--min', '4']);
    assert.equal(none.code, 0);
    assert.equal(none.out, '');
  }],
  ['kinds --only', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['kinds', f, '--only', 'deploy*']).out, text([['deploy', 2], ['deploy.canary', 1]]));
    assert.equal(ctx.cli(['kinds', f, '--only', '!build']).out, text([['deploy', 2], ['deploy.canary', 1], ['request', 1]]));
    assert.equal(ctx.cli(['kinds', f, '--only', 'deploy*,!deploy.canary', '--min', '2']).out, text([['deploy', 2]]));
    assert.equal(ctx.cli(['kinds', f, '--only', 'nothing']).out, '');
    assert.equal(ctx.cli(['kinds', f, '--only=']).out, text([['build', 3], ['deploy', 2], ['deploy.canary', 1], ['request', 1]]));
  }],
  ['kinds --per', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['kinds', f, '--per', 'hour']).out, text([[K('10:00:00'), 5], [K('11:00:00'), 2]]));
    assert.equal(ctx.cli(['kinds', f, '--per', 'minute']).out, text([[K('10:00:00'), 2], [K('10:01:00'), 2], [K('10:03:00'), 1], [K('11:00:00'), 2]]));
    assert.equal(ctx.cli(['kinds', f, '--per', 'day']).out, text([['2026-03-01T00:00:00Z', 7]]));
    assert.equal(ctx.cli(['kinds', f, '--per', 'hour', '--only', 'build']).out, text([[K('10:00:00'), 1], [K('11:00:00'), 2]]));
    assert.equal(ctx.cli(['kinds', f, '--per', 'minute', '--min', '2']).out, text([[K('10:00:00'), 2], [K('10:01:00'), 2], [K('11:00:00'), 2]]));
  }],
  ['kinds --per --busiest', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['kinds', f, '--per', 'hour', '--busiest']).out, text([[K('10:00:00'), 5]]));
    assert.equal(ctx.cli(['kinds', '--busiest', '--per', 'minute', f]).out, text([[K('10:00:00'), 2]]));
    assert.equal(ctx.cli(['kinds', f, '--per', 'hour', '--only', 'build', '--busiest']).out, text([[K('11:00:00'), 2]]));
    assert.equal(ctx.cli(['kinds', f, '--per', 'minute', '--min', '9', '--busiest']).out, '');
    assert.equal(ctx.cli(['kinds', f, '--per', 'hour', '--only', 'nothing', '--busiest']).out, '');
  }],
  ['kinds --format', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['kinds', f, '--format', 'text']).out, ctx.cli(['kinds', f]).out);
    assert.equal(ctx.cli(['kinds', f, '--format', 'json', '--min', '2']).out, json([{ count: 3, kind: 'build' }, { count: 2, kind: 'deploy' }]));
    assert.equal(ctx.cli(['kinds', f, '--format', 'json', '--per', 'hour']).out, json([{ count: 5, key: K('10:00:00') }, { count: 2, key: K('11:00:00') }]));
    assert.equal(ctx.cli(['kinds', f, '--format', 'json', '--only', 'nothing']).out, '[]\n');
  }],
  ['kinds: usage errors write nothing to stdout', async (ctx) => {
    const f = file(ctx);
    for (const bad of [['--busiest'], ['--min', '0'], ['--min', 'x'], ['--min'], ['--min', '1.5'], ['--per', 'week'], ['--per'], ['--only', 'a,,b'], ['--only', '!'], ['--format', 'xml'], ['--bogus'], ['--per', 'hour', '--busiest', '--min', '-1']]) {
      const r = ctx.cli(['kinds', f, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['kinds']).code, 2);
    assert.equal(ctx.cli(['kinds', '/nonexistent/f']).code, 2);
    assert.equal(ctx.cli(['kinds', f, f]).code, 2);
  }],
  ['kinds: invalid lines and --strict', async (ctx) => {
    const g = ctx.file(`${LOG}not json\n`);
    const r = ctx.cli(['kinds', g]);
    assert.equal(r.code, 0);
    assert.equal(r.out, text([['build', 3], ['deploy', 2], ['deploy.canary', 1], ['request', 1]]));
    assert.match(r.err, /^line 8: bad-json$/m);
    const s = ctx.cli(['kinds', g, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['kinds', file(ctx), '--strict']).code, 0);
    assert.equal(ctx.cli(['kinds', ctx.file('')]).out, '');
  }],
  ['windows: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['windows: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['windows: --offset and --limit', async (ctx) => {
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
  ['windows: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['windows: --columns', async (ctx) => {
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
  ['windows: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, `${Math.min(2, rows.length)}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, `${rows.length - 1}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, `{\n  "count": ${rows.length}\n}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\n');
    assert.equal(ctx.cli(['windows', ctx.file(''), ...__BASE, '--count']).out, '0\n');
  }],
  ['windows: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['windows', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['windows: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ["--size","0"], ["--unit","week"]];
    for (const bad of bads) {
      const r = ctx.cli(['windows', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['windows']).code, 2);
    assert.equal(ctx.cli(['windows', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['windows', f, f, ...__BASE]).code, 2);
  }],
  ['windows: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['windows', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['windows', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['windows', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['windows', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(`^line ${__FX.length + 1}: bad-json$`, 'm'));
    const s = ctx.cli(['windows', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['windows', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, 0);
  }],
  ['windows: --size, --unit and --name', async (ctx) => {
    assert.deepEqual((await __base(ctx)).map((r) => r.sum), [2, 3, 3, 3]);
    assert.equal(__go(ctx, ['--name', 'n']).out, __render(await __base(ctx, { name: 'n' })));
    assert.deepEqual((await __base(ctx, { name: 'n', size: 1 })).map((r) => r.sum), [5, 1, 5, 7]);
    assert.equal(__go(ctx, ['--unit', 'hour']).out, __render(await __base(ctx, { unit: 'hour' })));
    assert.equal(ctx.cli(['windows', ctx.file(__LOG), '--size', '3', '--name', 'm']).out, __render(await __base(ctx, { name: 'm', size: 3 })));
    assert.equal(ctx.cli(['windows', ctx.file(__LOG)]).code, 2);
    assert.equal(ctx.cli(['windows', ctx.file(__LOG), '--size', '2', '--name', '']).code, 2);
  }],
]);

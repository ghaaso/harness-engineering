import assert from 'node:assert/strict';
import { runCases, line } from '../lib/h.mjs';
import { line as __line } from '../lib/h.mjs';

const E = [
  ['a', '2026-03-01T10:00:00Z', 'x', { n: 60 }],
  ['b', '2026-03-01T10:00:30Z', 'x', { n: 60 }],
  ['c', '2026-03-01T10:01:00Z', 'x', { n: 30 }],
  ['d', '2026-03-01T10:02:30Z', 'x', { n: 60, other: 5 }],
];
const T = (s) => `2026-03-01T${s}Z`;
const head = (a, b, d) => `first: ${a}\nlast: ${b}\nspan: ${d}\n`;
const json = (o) => `${JSON.stringify(o, null, 2)}\n`;
const LOG = E.map(([id, time, kind, counts]) => line(id, time, kind, counts)).join('\n') + '\n';
const file = (ctx) => ctx.file(LOG);
const __FX = [["a","2026-03-01T10:00:00Z","x",{"n":60}],["b","2026-03-01T10:00:30Z","x",{"n":60}],["c","2026-03-01T10:01:00Z","x",{"n":30}],["d","2026-03-01T10:02:30Z","x",{"n":60}],["e","2026-03-01T10:03:00Z","x",{"n":120}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __COLS = [["key","str"],["value","num"]];
const __BASE = ["--by","n","--alpha","0.5"];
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
  return m.ewma(events, o.by ?? 'n', o.unit ?? 'minute', o.alpha ?? 0.5).map((r) => ({ key: r.key, value: r.value }));
};
const __base = async (ctx, o = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  return __rows(ctx, parseLog(__LOG).events, o);
};
const __go = (ctx, extra, input) => ctx.cli(['smooth', ctx.file(__LOG), ...__BASE, ...extra], input);
await runCases('C6.works', [
  ['span: first, last and the duration', async (ctx) => {
    const r = ctx.cli(['span', file(ctx)]);
    assert.equal(r.code, 0);
    assert.equal(r.out, head(T('10:00:00'), T('10:02:30'), '2m 30s'));
    assert.equal(r.err, '');
  }],
  ['span: the way durations are written', async (ctx) => {
    const run = (times) => ctx.cli(['span', ctx.file(times.map((t, i) => line(`e${i}`, t, 'x')).join('\n'))]).out;
    assert.equal(run(['2026-03-01T10:00:00Z', '2026-03-01T11:02:05Z']), head('2026-03-01T10:00:00Z', '2026-03-01T11:02:05Z', '1h 2m 5s'));
    assert.equal(run(['2026-03-01T10:00:00Z', '2026-03-01T10:00:00.250Z']), head('2026-03-01T10:00:00Z', '2026-03-01T10:00:00.250Z', '250ms'));
    assert.equal(run(['2026-03-01T10:00:00Z', '2026-03-02T11:00:00Z']), head('2026-03-01T10:00:00Z', '2026-03-02T11:00:00Z', '1d 1h'));
    assert.equal(run(['2026-03-01T10:00:00Z', '2026-03-01T10:00:01.001Z']), head('2026-03-01T10:00:00Z', '2026-03-01T10:00:01.001Z', '1s 1ms'));
    assert.equal(run(['2026-03-01T10:00:00Z', '2026-03-01T10:01:00Z']), head('2026-03-01T10:00:00Z', '2026-03-01T10:01:00Z', '1m'));
    assert.equal(run(['2026-03-01T10:00:00Z']), head('2026-03-01T10:00:00Z', '2026-03-01T10:00:00Z', '0s'));
    assert.equal(run(['2026-03-01T10:05:00Z', '2026-03-01T10:00:00Z']), head('2026-03-01T10:00:00Z', '2026-03-01T10:05:00Z', '5m'));
  }],
  ['span: no events, options either side, standard input', async (ctx) => {
    assert.equal(ctx.cli(['span', ctx.file('')]).out, head('-', '-', '0s'));
    const want = head(T('10:00:00'), T('10:02:30'), '2m 30s');
    assert.equal(ctx.cli(['span', '-'], LOG).out, want);
    assert.equal(ctx.cli(['span', '--strict', file(ctx)]).out, want);
    assert.equal(ctx.cli(['span', file(ctx), '--strict']).out, want);
  }],
  ['span --count', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['span', f, '--count', 'n:50..']).out, head(T('10:00:00'), T('10:02:30'), '2m 30s'));
    assert.equal(ctx.cli(['span', f, '--count', 'n:..40']).out, head(T('10:01:00'), T('10:01:00'), '0s'));
    assert.equal(ctx.cli(['span', f, '--count', 'n:61..']).out, head('-', '-', '0s'));
    assert.equal(ctx.cli(['span', f, '--count', 'other:1..9']).out, head(T('10:02:30'), T('10:02:30'), '0s'));
    assert.equal(ctx.cli(['span', '--count=n:30..30', f]).out, head(T('10:01:00'), T('10:01:00'), '0s'));
  }],
  ['span --rate', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['span', f, '--rate', 'n']).out, `${head(T('10:00:00'), T('10:02:30'), '2m 30s')}rate n: 1.4\n`);
    assert.equal(ctx.cli(['span', f, '--rate', 'other']).out.split('\n')[3], 'rate other: 0.033');
    assert.equal(ctx.cli(['span', f, '--rate', 'nothing']).out.split('\n')[3], 'rate nothing: 0');
    assert.equal(ctx.cli(['span', f, '--rate', 'n', '--count', 'n:50..']).out.split('\n')[3], 'rate n: 1.2');
    assert.equal(ctx.cli(['span', f, '--rate', 'n', '--count', 'n:..40']).out.split('\n')[3], 'rate n: 0');
  }],
  ['span --rate --unit', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['span', f, '--rate', 'n', '--unit', 'minute']).out, `${head(T('10:00:00'), T('10:02:30'), '2m 30s')}peak n: ${T('10:00:00')} 2\n`);
    assert.equal(ctx.cli(['span', f, '--rate', 'n', '--unit', 'hour']).out.split('\n')[3], `peak n: ${T('10:00:00')} 0.0583`);
    assert.equal(ctx.cli(['span', f, '--unit', 'day', '--rate', 'n', '--count', 'n:61..']).out.split('\n')[3], 'peak n: -');
    assert.equal(ctx.cli(['span', f, '--rate', 'n', '--unit', 'minute', '--count', 'n:..40']).out.split('\n')[3], `peak n: ${T('10:01:00')} 0.5`);
  }],
  ['span --format json', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['span', f, '--format', 'text']).out, ctx.cli(['span', f]).out);
    assert.equal(ctx.cli(['span', f, '--format', 'json']).out, json({ first: T('10:00:00'), last: T('10:02:30'), spanMs: 150000 }));
    assert.equal(ctx.cli(['span', f, '--format', 'json', '--rate', 'n']).out, json({ first: T('10:00:00'), last: T('10:02:30'), rate: 1.4, spanMs: 150000 }));
    assert.equal(ctx.cli(['span', f, '--format', 'json', '--rate', 'n', '--unit', 'minute']).out, json({ first: T('10:00:00'), last: T('10:02:30'), peak: { key: T('10:00:00'), rate: 2, total: 120 }, spanMs: 150000 }));
    assert.equal(ctx.cli(['span', f, '--format', 'json', '--count', 'n:61..', '--rate', 'n', '--unit', 'hour']).out, json({ first: null, last: null, peak: null, spanMs: 0 }));
  }],
  ['span: usage errors write nothing to stdout', async (ctx) => {
    const f = file(ctx);
    for (const bad of [['--unit', 'hour'], ['--rate', 'n', '--unit', 'week'], ['--rate', ''], ['--rate'], ['--count', 'x'], ['--count', 'n:5..3'], ['--count', 'n:a..'], ['--format', 'xml'], ['--bogus']]) {
      const r = ctx.cli(['span', f, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['span']).code, 2);
    assert.equal(ctx.cli(['span', '/nonexistent/f']).code, 2);
  }],
  ['span: invalid lines and --strict', async (ctx) => {
    const g = ctx.file(`${LOG}[1]\n`);
    const r = ctx.cli(['span', g]);
    assert.equal(r.code, 0);
    assert.equal(r.out, head(T('10:00:00'), T('10:02:30'), '2m 30s'));
    assert.match(r.err, /^line 5: bad-json$/m);
    const s = ctx.cli(['span', g, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
  }],
  ['smooth: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['smooth: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['smooth: --offset and --limit', async (ctx) => {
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
  ['smooth: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['smooth: --columns', async (ctx) => {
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
  ['smooth: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, `${Math.min(2, rows.length)}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, `${rows.length - 1}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, `{\n  "count": ${rows.length}\n}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\n');
    assert.equal(ctx.cli(['smooth', ctx.file(''), ...__BASE, '--count']).out, '0\n');
  }],
  ['smooth: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['smooth', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['smooth: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ["--alpha","0"], ["--alpha","1.5"], ["--unit","week"]];
    for (const bad of bads) {
      const r = ctx.cli(['smooth', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['smooth']).code, 2);
    assert.equal(ctx.cli(['smooth', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['smooth', f, f, ...__BASE]).code, 2);
  }],
  ['smooth: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['smooth', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['smooth', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['smooth', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['smooth', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(`^line ${__FX.length + 1}: bad-json$`, 'm'));
    const s = ctx.cli(['smooth', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['smooth', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, 0);
  }],
  ['smooth: --alpha, --by and --unit', async (ctx) => {
    assert.deepEqual((await __base(ctx)).map((r) => r.value), [2, 1.25, 1.125, 1.5625]);
    assert.equal(ctx.cli(['smooth', ctx.file(__LOG), '--by', 'n', '--alpha', '1']).out, __render(await __base(ctx, { alpha: 1 })));
    assert.equal(ctx.cli(['smooth', ctx.file(__LOG), '--by', 'n', '--alpha', '0.25', '--unit', 'hour']).out, __render(await __base(ctx, { alpha: 0.25, unit: 'hour' })));
    assert.equal(ctx.cli(['smooth', ctx.file(__LOG), '--by', 'n']).code, 2);
    assert.equal(ctx.cli(['smooth', ctx.file(__LOG), '--alpha', '0.5']).code, 2);
    assert.equal(ctx.cli(['smooth', ctx.file(__LOG), '--by', 'nothing', '--alpha', '0.5']).out, __render(await __base(ctx, { by: 'nothing' })));
  }],
]);

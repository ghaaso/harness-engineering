import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';
import { line as __line } from '../lib/h.mjs';

const K = 'request';
const M = 'src/kinds/request.js';
const L = (id, time, counts) => line(id, time, K, counts);
const rnd = (x) => Math.round(x * 10 ** 4) / 10 ** 4;
const mk = (id, time, req, opt = 0, x = 0) => ({ good: req - opt, errors: opt, calls: req, retries: x, id, rate: rnd(opt / req), t: Date.parse(time), time });
const C = (req, opt, x) => {
  const c = { calls: req };
  if (opt !== undefined) c.errors = opt;
  if (x !== undefined) c.retries = x;
  return c;
};
const sorted = (o) => JSON.stringify(Object.keys(o)) === JSON.stringify([...Object.keys(o)].sort());
const __FX = [["r3","2026-03-01T10:02:00Z","request",{"calls":8,"errors":2}],["r1","2026-03-01T10:00:00Z","request",{"calls":4,"errors":1,"retries":3}],["r2","2026-03-01T10:01:00Z","request",{"calls":10,"errors":5}],["r4","2026-03-01T10:03:00Z","request",{"calls":5,"errors":0}],["r5","2026-03-01T10:03:00Z","request",{"calls":2,"errors":1}],["z","2026-03-01T10:04:00Z","other",{"x":1}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __COLS = [["id","str"],["time","str"],["calls","num"],["errors","num"],["rate","num"]];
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
  const m = await ctx.imp('src/kinds/request.js');
  let list = events.records;
  if (o['min-rate'] !== undefined) list = list.filter((r) => r.rate >= o['min-rate']);
  if (o.worst) {
    const w = m.summarizeRequests(events.records).worst;
    list = list.filter((r) => r.id === w);
  }
  return list.map((r) => ({ id: r.id, time: r.time, calls: r.calls, errors: r.errors, rate: r.rate }));
};
const __base = async (ctx, o = {}) => {
  return __rows(ctx, (await ctx.imp('src/kinds/request.js')).readRequests(__LOG), o);
};
const __go = (ctx, extra, input) => ctx.cli(['requests', ctx.file(__LOG), ...__BASE, ...extra], input);
await runCases('C1.works', [
  ['a record with derived numbers, keys in order', async (ctx) => {
    const m = await ctx.imp(M);
    const r = m.readRequests(log(L('a', '2026-03-01T10:00:00Z', C(4, 1, 9))));
    assert.deepEqual(r.errors, []);
    assert.deepEqual(r.records, [mk('a', '2026-03-01T10:00:00Z', 4, 1, 9)]);
    assert.ok(sorted(r.records[0]));
  }],
  ['optional counts default to zero, other counts are ignored', async (ctx) => {
    const m = await ctx.imp(M);
    const r = m.readRequests(log(L('a', '2026-03-01T10:00:00Z', { calls: 5, zzz: 7 })));
    assert.deepEqual(r.records, [mk('a', '2026-03-01T10:00:00Z', 5)]);
    assert.deepEqual(r.errors, []);
  }],
  ['the rate is rounded to 4 places', async (ctx) => {
    const m = await ctx.imp(M);
    const r = m.readRequests(log(L('a', '2026-03-01T10:00:00Z', C(3, 1)), L('b', '2026-03-01T10:00:01Z', C(3, 2)), L('c', '2026-03-01T10:00:02Z', C(7, 1))));
    assert.deepEqual(r.records.map((x) => x.rate), [rnd(1 / 3), rnd(2 / 3), rnd(1 / 7)]);
  }],
  ['other kinds are skipped without error', async (ctx) => {
    const m = await ctx.imp(M);
    const r = m.readRequests(log(line('z', '2026-03-01T10:00:00Z', 'other', { calls: 0 }), L('a', '2026-03-01T10:00:01Z', C(2, 0))));
    assert.deepEqual(r.errors, []);
    assert.deepEqual(r.records.map((x) => x.id), ['a']);
  }],
  ['bad counts are errors on the right lines', async (ctx) => {
    const m = await ctx.imp(M);
    const r = m.readRequests(log(L('a', '2026-03-01T10:00:00Z', C(2, 3)), L('b', '2026-03-01T10:00:01Z', { other: 1 }), L('c', '2026-03-01T10:00:02Z', C(0, 0)), L('d', '2026-03-01T10:00:03Z', C(2, 1)), L('e', '2026-03-01T10:00:04Z', C(2, 2)), L('f', '2026-03-01T10:00:05Z', { errors: 1 })));
    assert.deepEqual(r.errors, [{ code: 'bad-counts', line: 1 }, { code: 'bad-counts', line: 2 }, { code: 'bad-counts', line: 3 }, { code: 'bad-counts', line: 6 }]);
    assert.deepEqual(r.records.map((x) => x.id), ['d', 'e']);
  }],
  ['parse errors are carried; errors and records sorted', async (ctx) => {
    const m = await ctx.imp(M);
    const r = m.readRequests(log(L('b', '2026-03-01T10:00:05Z', C(2, 1)), 'garbage', L('a', '2026-03-01T10:00:05Z', C(2, 1)), L('c', '2026-03-01T10:00:01Z', C(9, 3)), L('e', '2026-03-01T10:00:00Z', C(1, 2)), '{"id":"q"}'));
    assert.deepEqual(r.errors, [{ code: 'bad-json', line: 2 }, { code: 'bad-counts', line: 5 }, { code: 'missing-field', line: 6 }]);
    assert.deepEqual(r.records.map((x) => x.id), ['c', 'a', 'b']);
    assert.deepEqual(m.readRequests(''), { errors: [], records: [] });
  }],
  ['describe', async (ctx) => {
    const m = await ctx.imp(M);
    const one = (req, opt) => m.describeRequest(m.readRequests(log(L('a', '2026-03-01T10:00:00Z', C(req, opt)))).records[0]);
    assert.equal(one(3, 1), `a: 2/3 good, 33.3% errors`);
    assert.equal(one(8, 3), 'a: 5/8 good, 37.5% errors');
    assert.equal(one(5, 0), 'a: 5/5 good, 0.0% errors');
    assert.equal(one(2, 2), 'a: 0/2 good, 100.0% errors');
  }],
  ['summarize', async (ctx) => {
    const m = await ctx.imp(M);
    const { records } = m.readRequests(log(L('a', '2026-03-01T10:00:00Z', C(4, 1, 5)), L('b', '2026-03-01T10:00:01Z', C(6, 3, 2)), L('c', '2026-03-01T10:00:02Z', C(10, 0))));
    const s = m.summarizeRequests(records);
    assert.deepEqual(s, { errorsTotal: 4, callsTotal: 20, retriesTotal: 7, count: 3, rate: rnd(4 / 20), worst: 'b' });
    assert.ok(sorted(s));
  }],
  ['summarize: empty, ties, worst by rate', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.summarizeRequests([]), { errorsTotal: 0, callsTotal: 0, retriesTotal: 0, count: 0, rate: 0, worst: null });
    const r = m.readRequests(log(L('z', '2026-03-01T10:00:00Z', C(4, 2)), L('m', '2026-03-01T10:00:01Z', C(10, 5)), L('k', '2026-03-01T10:00:02Z', C(3, 1)))).records;
    assert.equal(m.summarizeRequests(r).worst, 'm');
    const r2 = m.readRequests(log(L('x', '2026-03-01T10:00:00Z', C(4, 0)), L('w', '2026-03-01T10:00:01Z', C(9, 0)))).records;
    assert.equal(m.summarizeRequests(r2).worst, 'w');
    const r3 = m.readRequests(log(L('x', '2026-03-01T10:00:00Z', C(4, 1)), L('y', '2026-03-01T10:00:01Z', C(5, 4)))).records;
    assert.equal(m.summarizeRequests(r3).worst, 'y');
  }],
  ['group by hour and day', async (ctx) => {
    const m = await ctx.imp(M);
    const { records } = m.readRequests(log(L('a', '2026-03-01T10:05:00Z', C(4, 1)), L('b', '2026-03-01T10:55:00.500Z', C(6, 3)), L('c', '2026-03-01T12:00:00Z', C(2, 0)), L('d', '2026-03-02T01:00:00Z', C(5, 5))));
    const h = m.groupRequests(records, 'hour');
    assert.deepEqual(h, [{ errors: 4, calls: 10, count: 2, key: '2026-03-01T10:00:00Z' }, { errors: 0, calls: 2, count: 1, key: '2026-03-01T12:00:00Z' }, { errors: 5, calls: 5, count: 1, key: '2026-03-02T01:00:00Z' }]);
    const d = m.groupRequests(records, 'day');
    assert.deepEqual(d, [{ errors: 4, calls: 12, count: 3, key: '2026-03-01T00:00:00Z' }, { errors: 5, calls: 5, count: 1, key: '2026-03-02T00:00:00Z' }]);
    assert.ok(sorted(h[0]));
    assert.deepEqual(m.groupRequests([], 'day'), []);
  }],
  ['group: wrong units', async (ctx) => {
    const m = await ctx.imp(M);
    for (const u of ['minute', 'week', '', undefined, 'toString']) assert.throws(() => m.groupRequests([], u), RangeError, String(u));
  }],
  ['the line form', async (ctx) => {
    const m = await ctx.imp(M);
    const { records } = m.readRequests(log(L('a', '2026-03-01T10:00:00Z', C(4, 1, 9)), L('b', '2026-03-01T10:00:01.250Z', C(4))));
    assert.equal(m.requestToLine(records[0]), JSON.stringify({ counts: Object.fromEntries(['errors', 'calls', 'retries'].sort().map((k) => [k, { errors: 1, calls: 4, retries: 9 }[k]])), id: 'a', kind: 'request', time: '2026-03-01T10:00:00Z' }));
    assert.equal(m.requestToLine(records[1]), '{"counts":{"calls":4},"id":"b","kind":"request","time":"2026-03-01T10:00:01.250Z"}');
    assert.deepEqual(m.readRequests(`${m.requestToLine(records[0])}\n${m.requestToLine(records[1])}\n`).records, records);
  }],
  ['the registry lists the reader', async (ctx) => {
    const reg = await ctx.imp('src/kinds/index.js');
    const m = await ctx.imp(M);
    const text = log(L('a', '2026-03-01T10:00:00Z', C(4, 1)), 'bad');
    assert.deepEqual(reg.readKind(K, text), m.readRequests(text));
    assert.ok(reg.kindNames().includes(K));
    assert.equal(reg.readers[K], m.readRequests);
  }],
  ['requests: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['requests: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['requests: --offset and --limit', async (ctx) => {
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
  ['requests: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['requests: --columns', async (ctx) => {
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
  ['requests: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, `${Math.min(2, rows.length)}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, `${rows.length - 1}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, `{\n  "count": ${rows.length}\n}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\n');
    assert.equal(ctx.cli(['requests', ctx.file(''), ...__BASE, '--count']).out, '0\n');
  }],
  ['requests: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['requests', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['requests: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ["--min-rate","2"], ["--min-rate","x"], ["--min-rate"]];
    for (const bad of bads) {
      const r = ctx.cli(['requests', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['requests']).code, 2);
    assert.equal(ctx.cli(['requests', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['requests', f, f, ...__BASE]).code, 2);
  }],
  ['requests: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['requests', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['requests', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['requests', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['requests', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(`^line ${__FX.length + 1}: bad-json$`, 'm'));
    const s = ctx.cli(['requests', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['requests', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, 0);
  }],
  ['requests: --min-rate and --worst', async (ctx) => {
    const all = await __base(ctx);
    assert.deepEqual(all.map((r) => r.id), ['r1', 'r2', 'r3', 'r4', 'r5']);
    assert.equal(__go(ctx, ['--min-rate', '0.5']).out, __render(await __base(ctx, { 'min-rate': 0.5 })));
    assert.deepEqual((await __base(ctx, { 'min-rate': 0.5 })).map((r) => r.id), ['r2', 'r5']);
    assert.equal(__go(ctx, ['--min-rate=1']).out, '');
    assert.equal(__go(ctx, ['--min-rate', '0']).out, __render(all));
    assert.equal(__go(ctx, ['--worst']).out, __render(await __base(ctx, { worst: true })));
    assert.deepEqual((await __base(ctx, { worst: true })).map((r) => r.id), ['r2']);
    assert.equal(__go(ctx, ['--worst', '--min-rate', '0.9']).out, '');
  }],
]);

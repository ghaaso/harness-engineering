import assert from 'node:assert/strict';
import { runCases, ev as evh } from '../lib/h.mjs';
import { line as __line } from '../lib/h.mjs';

const M = 'src/validate/order.js';
const ev = (id, time, kind, counts, line) => evh(id, time, kind, counts, line);
const T = (s) => `2026-03-01T10:00:${s}Z`;
const E = [ev('a', T('05'), 'k', {}, 1), ev('b', T('10'), 'k', {}, 2), ev('c', T('07'), 'k', {}, 3), ev('d', T('20'), 'k', {}, 4), ev('e', T('15'), 'k', {}, 5), ev('f', T('16'), 'k', {}, 6), ev('g', T('16'), 'k', {}, 7)];
const ids = (l) => l.map((e) => e.id).join('');
const __FX = [["a","2026-03-01T10:00:05Z","k",{}],["b","2026-03-01T10:00:10Z","k",{}],["c","2026-03-01T10:00:07Z","k",{}],["d","2026-03-01T10:00:20Z","k",{}],["e","2026-03-01T10:00:15Z","k",{}],["f","2026-03-01T10:00:16Z","k",{}],["g","2026-03-01T10:00:16Z","k",{}],["h","2026-03-01T10:00:01Z","k",{}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __COLS = [["from","num"],["to","num"],["events","num"]];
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
  const m = await ctx.imp('src/validate/order.js');
  return m.orderedRuns(events).map((r) => ({ events: events.filter((e) => e.line >= r.from && e.line <= r.to).length, from: r.from, to: r.to })).filter((r) => r.events >= (o.min ?? 1));
};
const __base = async (ctx, o = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  return __rows(ctx, parseLog(__LOG).events, o);
};
const __go = (ctx, extra, input) => ctx.cli(['runs', ctx.file(__LOG), ...__BASE, ...extra], input);
await runCases('B5.works', [
  ['checkOrder', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.checkOrder(E), [{ code: 'out-of-order', id: 'c', line: 3 }, { code: 'out-of-order', id: 'e', line: 5 }]);
    assert.deepEqual(m.checkOrder([]), []);
    assert.deepEqual(m.checkOrder(E.slice(0, 2)), []);
    assert.deepEqual(m.checkOrder([E[5], E[6]]), []);
    assert.deepEqual(m.checkOrder([E[6], E[5], E[4]]).map((p) => p.id), ['e']);
  }],
  ['checkOrder: compares with the event just before, sorted by line', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.checkOrder([E[3], E[4], E[5]]).map((p) => p.id), ['e']);
    assert.deepEqual(m.checkOrder([E[3], E[0], E[1]]).map((p) => p.id), ['a']);
    const L = [ev('x', T('10'), 'k', {}, 9), ev('y', T('09'), 'k', {}, 2), ev('z', T('08'), 'k', {}, 4)];
    assert.deepEqual(m.checkOrder(L).map((p) => p.line), [2, 4]);
  }],
  ['sortEvents', async (ctx) => {
    const m = await ctx.imp(M);
    const s = m.sortEvents(E);
    assert.equal(ids(s), 'acbefgd');
    assert.ok(s.every((e) => E.includes(e)));
    assert.equal(ids(E), 'abcdefg');
    assert.equal(ids(m.sortEvents([E[6], E[5]])), 'gf');
    assert.equal(ids(m.sortEvents([E[5], E[6]])), 'fg');
    assert.deepEqual(m.sortEvents([]), []);
  }],
  ['longestRun', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.longestRun(E), 3);
    assert.equal(m.longestRun([]), 0);
    assert.equal(m.longestRun([E[0]]), 1);
    assert.equal(m.longestRun([E[3], E[4]]), 1);
    assert.equal(m.longestRun([E[5], E[6], E[5]]), 3);
    assert.equal(m.longestRun([E[0], E[1], E[3], E[2]]), 3);
  }],
  ['orderedRuns', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.orderedRuns(E), [{ from: 1, to: 2 }, { from: 3, to: 4 }, { from: 5, to: 7 }]);
    assert.deepEqual(m.orderedRuns([]), []);
    assert.deepEqual(m.orderedRuns([E[4]]), [{ from: 5, to: 5 }]);
    assert.deepEqual(m.orderedRuns([E[1], E[0], E[2]]), [{ from: 2, to: 2 }, { from: 1, to: 3 }]);
    assert.deepEqual(m.orderedRuns([E[5], E[6]]), [{ from: 6, to: 7 }]);
  }],
  ['maxLateness', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.maxLateness(E), 5000);
    assert.equal(m.maxLateness(E.slice(0, 3)), 3000);
    assert.equal(m.maxLateness([E[0], E[1]]), 0);
    assert.equal(m.maxLateness([]), 0);
    assert.equal(m.maxLateness([E[3], E[0], E[4]]), 15000);
    assert.equal(m.maxLateness([E[5], E[6]]), 0);
  }],
  ['isOrdered, bad arguments, nothing changed', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.isOrdered(E), false);
    assert.equal(m.isOrdered(m.sortEvents(E)), true);
    assert.equal(m.isOrdered([]), true);
    for (const bad of [null, undefined, 'x', {}, 5]) for (const fn of ['checkOrder', 'sortEvents', 'longestRun', 'orderedRuns', 'maxLateness', 'isOrdered']) assert.throws(() => m[fn](bad), TypeError, fn);
    const copy = JSON.stringify(E);
    m.sortEvents(E);
    m.checkOrder(E);
    assert.equal(JSON.stringify(E), copy);
  }],
  ['the registry and the check subcommand', async (ctx) => {
    const reg = await ctx.imp('src/validate/index.js');
    const m = await ctx.imp(M);
    assert.ok(reg.validatorNames().includes('order'));
    assert.deepEqual(reg.runValidators(E, ['order']), m.checkOrder(E));
    const f = ctx.file(E.map((e) => JSON.stringify({ counts: e.counts, id: e.id, kind: e.kind, time: e.time })).join('\n'));
    const r = ctx.cli(['check', f, '--validators', 'order']);
    assert.equal(r.code, 0);
    assert.equal(r.out, 'line 3: out-of-order c\nline 5: out-of-order e\n');
  }],
  ['runs: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['runs: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['runs: --offset and --limit', async (ctx) => {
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
  ['runs: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['runs: --columns', async (ctx) => {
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
  ['runs: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, `${Math.min(2, rows.length)}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, `${rows.length - 1}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, `{\n  "count": ${rows.length}\n}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\n');
    assert.equal(ctx.cli(['runs', ctx.file(''), ...__BASE, '--count']).out, '0\n');
  }],
  ['runs: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['runs', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['runs: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ["--min","0"], ["--min","x"]];
    for (const bad of bads) {
      const r = ctx.cli(['runs', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['runs']).code, 2);
    assert.equal(ctx.cli(['runs', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['runs', f, f, ...__BASE]).code, 2);
  }],
  ['runs: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['runs', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['runs', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['runs', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['runs', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(`^line ${__FX.length + 1}: bad-json$`, 'm'));
    const s = ctx.cli(['runs', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['runs', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, 0);
  }],
  ['runs: --min', async (ctx) => {
    assert.deepEqual((await __base(ctx)).map((r) => [r.from, r.to, r.events]), [[1, 2, 2], [3, 4, 2], [5, 7, 3], [8, 8, 1]]);
    assert.equal(__go(ctx, ['--min', '2']).out, __render(await __base(ctx, { min: 2 })));
    assert.deepEqual((await __base(ctx, { min: 3 })).map((r) => r.from), [5]);
    assert.equal(__go(ctx, ['--min', '4']).out, '');
  }],
]);

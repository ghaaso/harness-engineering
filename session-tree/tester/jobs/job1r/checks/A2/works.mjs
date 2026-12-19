import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';
import { line as __line } from '../lib/h.mjs';

const M = 'src/filters/by-kind.js';
const EVS = [
  ev('e1', '2026-03-01T10:00:00Z', 'deploy', { failed: 1, files: 12 }, 1),
  ev('e2', '2026-03-01T10:00:30Z', 'build', { cached: 5, targets: 8 }, 2),
  ev('e3', '2026-03-01T10:01:10Z', 'request', { calls: 40, errors: 2 }, 3),
  ev('e4', '2026-03-01T10:02:00.500Z', 'deploy.canary', { files: 3 }, 4),
  ev('e5', '2026-03-01T10:03:00Z', 'build.cached', {}, 5),
  ev('e6', '2026-03-01T10:04:00Z', 'request', { calls: 1 }, 6),
];
const ids = (list) => list.map((e) => e.id).join(',');
const GOOD = [
  [{ include: ['deploy'], exclude: [] }, 'e1'],
  [{ include: ['deploy*'], exclude: [] }, 'e1,e4'],
  [{ include: [], exclude: ['build*'] }, 'e1,e3,e4,e6'],
  [{ include: ['deploy*', 'request'], exclude: ['deploy.canary'] }, 'e1,e3,e6'],
  [{ include: [], exclude: [] }, 'e1,e2,e3,e4,e5,e6'],
  [{ include: ['*'], exclude: ['request'] }, 'e1,e2,e4,e5'],
  [{ include: ['nothing'], exclude: [] }, ''],
  [{ include: ['deploy'] }, 'e1'],
  [{ exclude: ['deploy*', 'build*'] }, 'e3,e6'],
  [{ include: ['build', 'build.cached'], exclude: ['build.cached'] }, 'e2'],
];
const complement = (r) => EVS.map((e) => e.id).filter((i) => !r.split(',').includes(i)).join(',');
const sorted = (o) => JSON.stringify(Object.keys(o)) === JSON.stringify([...Object.keys(o)].sort());
const __FX = [["e1","2026-03-01T10:00:00Z","deploy",{"failed":1,"files":12}],["e2","2026-03-01T10:00:30Z","build",{"cached":5,"targets":8}],["e3","2026-03-01T10:01:10Z","request",{"calls":40,"errors":2}],["e4","2026-03-01T10:02:00.500Z","deploy.canary",{"files":3}],["e5","2026-03-01T10:03:00Z","build.cached",{}],["e6","2026-03-01T10:04:00Z","request",{"calls":1}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __COLS = [["line","num"],["id","str"],["kind","str"]];
const __BASE = ["--spec","deploy*,request"];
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
  const m = await ctx.imp('src/filters/by-kind.js');
  const spec = m.parseKindSpec(o.spec ?? "deploy*,request");
  return (o.reject ? m.rejectKind : m.byKind)(events, spec).map((e) => ({ id: e.id, kind: e.kind, line: e.line }));
};
const __base = async (ctx, o = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  return __rows(ctx, parseLog(__LOG).events, o);
};
const __go = (ctx, extra, input) => ctx.cli(['select-kind', ctx.file(__LOG), ...__BASE, ...extra], input);
await runCases('A2.works', [
  ['byKind: matching events in order, the same objects', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, want] of GOOD) {
      const r = m.byKind(EVS, spec);
      assert.equal(ids(r), want, JSON.stringify(spec));
      r.forEach((e) => assert.ok(EVS.includes(e)));
    }
    assert.notEqual(m.byKind(EVS, GOOD[GOOD.length - 1][0]), EVS);
    assert.deepEqual(m.byKind([], GOOD[0][0]), []);
  }],
  ['rejectKind: the others in order', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, want] of GOOD) assert.equal(ids(m.rejectKind(EVS, spec)), complement(want), JSON.stringify(spec));
    assert.deepEqual(m.rejectKind([], GOOD[0][0]), []);
  }],
  ['partitionByKind: both lists, keys in order', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, want] of GOOD) {
      const p = m.partitionByKind(EVS, spec);
      assert.ok(sorted(p));
      assert.deepEqual(Object.keys(p), ['matched', 'rest']);
      assert.equal(ids(p.matched), want);
      assert.equal(ids(p.rest), complement(want));
    }
  }],
  ['countKind', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, want] of GOOD) assert.equal(m.countKind(EVS, spec), want === '' ? 0 : want.split(',').length);
    assert.equal(m.countKind([], GOOD[0][0]), 0);
  }],
  ['bad events and bad specs throw', async (ctx) => {
    const m = await ctx.imp(M);
    for (const bad of [null, undefined, 'x', {}, 5]) {
      assert.throws(() => m.byKind(bad, GOOD[0][0]), TypeError);
      assert.throws(() => m.rejectKind(bad, GOOD[0][0]), TypeError);
      assert.throws(() => m.partitionByKind(bad, GOOD[0][0]), TypeError);
      assert.throws(() => m.countKind(bad, GOOD[0][0]), TypeError);
    }
    for (const bad of [null, 5, 'x', [], { include: 'a' }, { include: [1] }, { exclude: {} }, { include: ['a', null] }]) {
      assert.throws(() => m.byKind(EVS, bad), TypeError, JSON.stringify(bad));
      assert.throws(() => m.byKind([], bad), TypeError, 'also for no events');
      assert.throws(() => m.countKind(EVS, bad), TypeError);
      assert.throws(() => m.describeKindSpec(bad), TypeError);
    }
    for (const bad of []) {
      assert.throws(() => m.byKind(EVS, bad), RangeError, JSON.stringify(bad));
      assert.throws(() => m.rejectKind([], bad), RangeError);
    }
  }],
  ['arguments are not changed', async (ctx) => {
    const m = await ctx.imp(M);
    const copy = JSON.stringify(EVS);
    const spec = { include: ['deploy*'], exclude: ['deploy.canary'] };
    const specCopy = JSON.stringify(spec);
    m.byKind(EVS, spec);
    m.rejectKind(EVS, spec);
    m.partitionByKind(EVS, spec);
    assert.equal(JSON.stringify(EVS), copy);
    assert.equal(JSON.stringify(spec), specCopy);
  }],
  ['parseKindSpec: good texts', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.parseKindSpec('deploy'), { exclude: [], include: ['deploy'] });
    assert.deepEqual(m.parseKindSpec('deploy*,!deploy.canary'), { exclude: ['deploy.canary'], include: ['deploy*'] });
    assert.deepEqual(m.parseKindSpec('!build*'), { exclude: ['build*'], include: [] });
    assert.deepEqual(m.parseKindSpec('b,a,!z,!y'), { exclude: ['z', 'y'], include: ['b', 'a'] });
    assert.deepEqual(m.parseKindSpec(''), { exclude: [], include: [] });
    assert.deepEqual(m.parseKindSpec('*'), { exclude: [], include: ['*'] });
    for (const [t] of [['deploy'], ['deploy*,!deploy.canary'], ['!build*'], ['b,a,!z,!y'], [''], ['*']]) assert.ok(sorted(m.parseKindSpec(t)));
  }],
  ['parseKindSpec: bad texts', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [t, E] of [[',', TypeError], ['a,,b', TypeError], ['a,', TypeError], ['!', TypeError], ['a,!', TypeError], [undefined, TypeError], [5, TypeError]]) assert.throws(() => m.parseKindSpec(t), E, String(t));
  }],
  ['describeKindSpec and the way back', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, text] of [[{ include: ['a', 'b*'], exclude: ['c'] }, 'a,b*,!c'], [{ include: [], exclude: ['c', 'd'] }, '!c,!d'], [{ include: [], exclude: [] }, ''], [{ include: ['x'] }, 'x']]) {
      assert.equal(m.describeKindSpec(spec), text);
      const back = m.parseKindSpec(text);
      assert.equal(ids(m.byKind(EVS, back)), ids(m.byKind(EVS, spec)));
      assert.equal(m.describeKindSpec(back), text);
    }
    for (const [spec] of GOOD) assert.equal(ids(m.byKind(EVS, m.parseKindSpec(m.describeKindSpec(spec)))), ids(m.byKind(EVS, spec)));
  }],
  ['kindsOf', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.kindsOf(EVS), ['build', 'build.cached', 'deploy', 'deploy.canary', 'request']);
    assert.deepEqual(m.kindsOf([]), []);
    assert.deepEqual(m.kindsOf([EVS[2], EVS[5], EVS[2]]), ['request']);
    assert.deepEqual(m.kindsOf([ev('x', '2026-03-01T10:00:00Z', 'b'), ev('y', '2026-03-01T10:00:00Z', 'B'), ev('z', '2026-03-01T10:00:00Z', 'a')]), ['B', 'a', 'b']);
  }],
  ['select-kind: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['select-kind: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['select-kind: --offset and --limit', async (ctx) => {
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
  ['select-kind: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['select-kind: --columns', async (ctx) => {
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
  ['select-kind: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, `${Math.min(2, rows.length)}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, `${rows.length - 1}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, `{\n  "count": ${rows.length}\n}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\n');
    assert.equal(ctx.cli(['select-kind', ctx.file(''), ...__BASE, '--count']).out, '0\n');
  }],
  ['select-kind: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['select-kind', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['select-kind: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ["--spec","a,,b"], ["--spec","!"]];
    for (const bad of bads) {
      const r = ctx.cli(['select-kind', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['select-kind']).code, 2);
    assert.equal(ctx.cli(['select-kind', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['select-kind', f, f, ...__BASE]).code, 2);
  }],
  ['select-kind: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['select-kind', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['select-kind', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['select-kind', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['select-kind', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(`^line ${__FX.length + 1}: bad-json$`, 'm'));
    const s = ctx.cli(['select-kind', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['select-kind', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, 0);
  }],
  ['select-kind: --reject and another spec', async (ctx) => {
    const kept = await __base(ctx, {});
    const rejected = await __base(ctx, { reject: true });
    assert.equal(kept.length + rejected.length, 6);
    assert.equal(__go(ctx, ['--reject']).out, __render(rejected));
    const other = await __base(ctx, { spec: "!build*" });
    assert.equal(ctx.cli(['select-kind', ctx.file(__LOG), '--spec', "!build*"]).out, __render(other));
    assert.equal(ctx.cli(['select-kind', '--spec', "!build*", '--reject', ctx.file(__LOG)]).out, __render(await __base(ctx, { reject: true, spec: "!build*" })));
    assert.equal(ctx.cli(['select-kind', ctx.file(__LOG)]).code, 2);
  }],
]);

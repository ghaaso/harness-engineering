import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';
import { line as __line } from '../lib/h.mjs';

const M = 'src/filters/by-count.js';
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
  [{ max: null, min: 5, name: 'files' }, 'e1'],
  [{ max: 5, min: null, name: 'files' }, 'e2,e3,e4,e5,e6'],
  [{ max: 12, min: 3, name: 'files' }, 'e1,e4'],
  [{ max: 0, min: 0, name: 'files' }, 'e2,e3,e5,e6'],
  [{ max: null, min: null, name: 'files' }, 'e1,e2,e3,e4,e5,e6'],
  [{ min: 1, name: 'calls' }, 'e3,e6'],
  [{ max: 1, name: 'calls' }, 'e1,e2,e4,e5,e6'],
  [{ min: 41, name: 'calls' }, ''],
  [{ min: 3, max: 3, name: 'files' }, 'e4'],
];
const complement = (r) => EVS.map((e) => e.id).filter((i) => !r.split(',').includes(i)).join(',');
const sorted = (o) => JSON.stringify(Object.keys(o)) === JSON.stringify([...Object.keys(o)].sort());
const __FX = [["e1","2026-03-01T10:00:00Z","deploy",{"failed":1,"files":12}],["e2","2026-03-01T10:00:30Z","build",{"cached":5,"targets":8}],["e3","2026-03-01T10:01:10Z","request",{"calls":40,"errors":2}],["e4","2026-03-01T10:02:00.500Z","deploy.canary",{"files":3}],["e5","2026-03-01T10:03:00Z","build.cached",{}],["e6","2026-03-01T10:04:00Z","request",{"calls":1}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __COLS = [["line","num"],["id","str"],["kind","str"]];
const __BASE = ["--spec","files:3..12"];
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
  const m = await ctx.imp('src/filters/by-count.js');
  const spec = m.parseCountSpec(o.spec ?? "files:3..12");
  return (o.reject ? m.rejectCount : m.byCount)(events, spec).map((e) => ({ id: e.id, kind: e.kind, line: e.line }));
};
const __base = async (ctx, o = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  return __rows(ctx, parseLog(__LOG).events, o);
};
const __go = (ctx, extra, input) => ctx.cli(['select-count', ctx.file(__LOG), ...__BASE, ...extra], input);
await runCases('C2.works', [
  ['byCount: matching events in order, the same objects', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, want] of GOOD) {
      const r = m.byCount(EVS, spec);
      assert.equal(ids(r), want, JSON.stringify(spec));
      r.forEach((e) => assert.ok(EVS.includes(e)));
    }
    assert.notEqual(m.byCount(EVS, GOOD[GOOD.length - 1][0]), EVS);
    assert.deepEqual(m.byCount([], GOOD[0][0]), []);
  }],
  ['rejectCount: the others in order', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, want] of GOOD) assert.equal(ids(m.rejectCount(EVS, spec)), complement(want), JSON.stringify(spec));
    assert.deepEqual(m.rejectCount([], GOOD[0][0]), []);
  }],
  ['partitionByCount: both lists, keys in order', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, want] of GOOD) {
      const p = m.partitionByCount(EVS, spec);
      assert.ok(sorted(p));
      assert.deepEqual(Object.keys(p), ['matched', 'rest']);
      assert.equal(ids(p.matched), want);
      assert.equal(ids(p.rest), complement(want));
    }
  }],
  ['countCount', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, want] of GOOD) assert.equal(m.countCount(EVS, spec), want === '' ? 0 : want.split(',').length);
    assert.equal(m.countCount([], GOOD[0][0]), 0);
  }],
  ['bad events and bad specs throw', async (ctx) => {
    const m = await ctx.imp(M);
    for (const bad of [null, undefined, 'x', {}, 5]) {
      assert.throws(() => m.byCount(bad, GOOD[0][0]), TypeError);
      assert.throws(() => m.rejectCount(bad, GOOD[0][0]), TypeError);
      assert.throws(() => m.partitionByCount(bad, GOOD[0][0]), TypeError);
      assert.throws(() => m.countCount(bad, GOOD[0][0]), TypeError);
    }
    for (const bad of [null, 5, 'x', [], {}, { name: '' }, { name: 5 }, { name: 'x', min: -1 }, { name: 'x', max: 1.5 }, { name: 'x', min: '1' }]) {
      assert.throws(() => m.byCount(EVS, bad), TypeError, JSON.stringify(bad));
      assert.throws(() => m.byCount([], bad), TypeError, 'also for no events');
      assert.throws(() => m.countCount(EVS, bad), TypeError);
      assert.throws(() => m.describeCountSpec(bad), TypeError);
    }
    for (const bad of [{ name: 'x', min: 5, max: 3 }]) {
      assert.throws(() => m.byCount(EVS, bad), RangeError, JSON.stringify(bad));
      assert.throws(() => m.rejectCount([], bad), RangeError);
    }
  }],
  ['arguments are not changed', async (ctx) => {
    const m = await ctx.imp(M);
    const copy = JSON.stringify(EVS);
    const spec = { max: 12, min: 3, name: 'files' };
    const specCopy = JSON.stringify(spec);
    m.byCount(EVS, spec);
    m.rejectCount(EVS, spec);
    m.partitionByCount(EVS, spec);
    assert.equal(JSON.stringify(EVS), copy);
    assert.equal(JSON.stringify(spec), specCopy);
  }],
  ['parseCountSpec: good texts', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.parseCountSpec('files:3..12'), { max: 12, min: 3, name: 'files' });
    assert.deepEqual(m.parseCountSpec('files:..5'), { max: 5, min: null, name: 'files' });
    assert.deepEqual(m.parseCountSpec('files:3..'), { max: null, min: 3, name: 'files' });
    assert.deepEqual(m.parseCountSpec('files:..'), { max: null, min: null, name: 'files' });
    assert.deepEqual(m.parseCountSpec('a-b:0..0'), { max: 0, min: 0, name: 'a-b' });
    for (const [t] of [['files:3..12'], ['files:..5'], ['files:3..'], ['files:..'], ['a-b:0..0']]) assert.ok(sorted(m.parseCountSpec(t)));
  }],
  ['parseCountSpec: bad texts', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [t, E] of [['', TypeError], ['files', TypeError], [':1..2', TypeError], ['files:1', TypeError], ['files:a..2', TypeError], ['files:-1..2', TypeError], ['files:1.5..2', TypeError], ['files: 1..2', TypeError], [undefined, TypeError], ['files:5..3', RangeError]]) assert.throws(() => m.parseCountSpec(t), E, String(t));
  }],
  ['describeCountSpec and the way back', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, text] of [[{ max: 12, min: 3, name: 'files' }, 'files:3..12'], [{ max: null, min: null, name: 'files' }, 'files:..'], [{ max: 5, name: 'calls' }, 'calls:..5'], [{ min: 0, name: 'calls' }, 'calls:0..']]) {
      assert.equal(m.describeCountSpec(spec), text);
      const back = m.parseCountSpec(text);
      assert.equal(ids(m.byCount(EVS, back)), ids(m.byCount(EVS, spec)));
      assert.equal(m.describeCountSpec(back), text);
    }
    for (const [spec] of GOOD) assert.equal(ids(m.byCount(EVS, m.parseCountSpec(m.describeCountSpec(spec)))), ids(m.byCount(EVS, spec)));
  }],
  ['rangeOf', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.rangeOf(EVS, 'files'), { max: 12, min: 0 });
    assert.deepEqual(m.rangeOf(EVS, 'calls'), { max: 40, min: 0 });
    assert.deepEqual(m.rangeOf([EVS[0], EVS[3]], 'files'), { max: 12, min: 3 });
    assert.equal(m.rangeOf([], 'files'), null);
    assert.deepEqual(m.rangeOf(EVS, 'nothing'), { max: 0, min: 0 });
    for (const bad of ['', 5, undefined]) assert.throws(() => m.rangeOf(EVS, bad), TypeError);
  }],
  ['select-count: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['select-count: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['select-count: --offset and --limit', async (ctx) => {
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
  ['select-count: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['select-count: --columns', async (ctx) => {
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
  ['select-count: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, `${Math.min(2, rows.length)}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, `${rows.length - 1}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, `{\n  "count": ${rows.length}\n}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\n');
    assert.equal(ctx.cli(['select-count', ctx.file(''), ...__BASE, '--count']).out, '0\n');
  }],
  ['select-count: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['select-count', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['select-count: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ["--spec","files"], ["--spec","files:5..3"]];
    for (const bad of bads) {
      const r = ctx.cli(['select-count', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['select-count']).code, 2);
    assert.equal(ctx.cli(['select-count', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['select-count', f, f, ...__BASE]).code, 2);
  }],
  ['select-count: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['select-count', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['select-count', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['select-count', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['select-count', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(`^line ${__FX.length + 1}: bad-json$`, 'm'));
    const s = ctx.cli(['select-count', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['select-count', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, 0);
  }],
  ['select-count: --reject and another spec', async (ctx) => {
    const kept = await __base(ctx, {});
    const rejected = await __base(ctx, { reject: true });
    assert.equal(kept.length + rejected.length, 6);
    assert.equal(__go(ctx, ['--reject']).out, __render(rejected));
    const other = await __base(ctx, { spec: "calls:1.." });
    assert.equal(ctx.cli(['select-count', ctx.file(__LOG), '--spec', "calls:1.."]).out, __render(other));
    assert.equal(ctx.cli(['select-count', '--spec', "calls:1..", '--reject', ctx.file(__LOG)]).out, __render(await __base(ctx, { reject: true, spec: "calls:1.." })));
    assert.equal(ctx.cli(['select-count', ctx.file(__LOG)]).code, 2);
  }],
]);

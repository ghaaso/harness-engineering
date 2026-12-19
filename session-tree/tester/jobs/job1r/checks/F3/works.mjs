import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';
import { S0, S1 } from '../lib/summ.mjs';
import { line as __line } from '../lib/h.mjs';

const L = log(line('a', '2026-03-01T10:00:05Z', 'build', { cached: 1, targets: 4 }), line('b', '2026-03-01T10:00:00Z', 'deploy', { files: 3 }), line('c', '2026-03-01T10:00:09Z', 'build', { targets: 2 }));
const __FX = [["a","2026-03-01T10:00:00Z","build",{"cached":1,"targets":4}],["b","2026-03-01T10:00:01Z","deploy",{"failed":1,"files":3}],["c","2026-03-01T10:00:02Z","build",{"targets":2}],["d","2026-03-01T10:00:03Z","request",{"calls":9,"errors":1}],["e","2026-03-01T10:00:04Z","deploy",{"files":5,"targets":1}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __COLS = [["name","str"],["total","num"],["kinds","num"]];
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
  const { summarize } = await ctx.imp('src/summary.js');
  const s = summarize(o.only ? events.filter((e) => o.only.includes(e.kind)) : events);
  return Object.keys(s.totals).map((name) => ({ kinds: Object.values(s.kinds).filter((k) => name in k.counts).length, name, total: s.totals[name] })).filter((r) => r.total >= (o.min ?? 0));
};
const __base = async (ctx, o = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  return __rows(ctx, parseLog(__LOG).events, o);
};
const __go = (ctx, extra, input) => ctx.cli(['counts', ctx.file(__LOG), ...__BASE, ...extra], input);
await runCases('F3.works', [
  ['formatJson: sorted at every depth, two spaces, final newline', async (ctx) => {
    const { formatJson } = await ctx.imp('src/format/json.js');
    assert.equal(formatJson({ b: 1, a: { z: [1, { y: 1, x: 2 }], m: null } }), '{\n  "a": {\n    "m": null,\n    "z": [\n      1,\n      {\n        "x": 2,\n        "y": 1\n      }\n    ]\n  },\n  "b": 1\n}\n');
    assert.equal(formatJson([]), '[]\n');
    assert.equal(formatJson(5), '5\n');
  }],
  ['formatText', async (ctx) => {
    const { formatText } = await ctx.imp('src/format/text.js');
    assert.equal(formatText(S1), 'events: 5\nfirst: 2026-03-01T10:00:00Z\nlast: 2026-03-01T10:09:00Z\nkind build: 2\nkind deploy: 3\ntotal cached: 3\ntotal failed: 1\ntotal files: 7\ntotal targets: 9\n');
    assert.equal(formatText(S0), 'events: 0\nfirst: -\nlast: -\n');
    const unsorted = { count: 2, first: 'f', kinds: { z: { count: 1, counts: {} }, a: { count: 1, counts: {} } }, last: 'l', totals: { y: 1, b: 2 } };
    assert.equal(formatText(unsorted), 'events: 2\nfirst: f\nlast: l\nkind a: 1\nkind z: 1\ntotal b: 2\ntotal y: 1\n');
  }],
  ['formats registry', async (ctx) => {
    const m = await ctx.imp('src/format/index.js');
    const { formatText } = await ctx.imp('src/format/text.js');
    const { formatJson } = await ctx.imp('src/format/json.js');
    const names = m.formatNames();
    assert.deepEqual(names, [...names].sort());
    assert.ok(names.includes('json') && names.includes('text'));
    assert.deepEqual(names, Object.keys(m.formats).sort());
    assert.equal(m.formatWith('text', S1), formatText(S1));
    assert.equal(m.formatWith('json', S1), formatJson(S1));
    assert.throws(() => m.formatWith('nope', S1), RangeError);
    assert.throws(() => m.formatWith('toString', S1), RangeError);
    for (const n of names) assert.equal(typeof m.formatWith(n, S1), 'string');
  }],
  ['validators registry: running, ordering, errors', async (ctx) => {
    const m = await ctx.imp('src/validate/index.js');
    assert.equal(typeof m.validators, 'object');
    assert.deepEqual(m.validatorNames(), Object.keys(m.validators).sort());
    assert.deepEqual(m.runValidators([], []), []);
    assert.deepEqual(m.runValidators([]), m.runValidators([], m.validatorNames()));
    assert.throws(() => m.runValidators([], ['no-such']), RangeError);
    assert.throws(() => m.runValidators([], ['toString']), RangeError);
    assert.throws(() => m.runValidators([], 'x'), TypeError);
    // an own validator put in the registry shows ordering and merging
    m.validators.zz1 = () => [{ code: 'b', id: 'q', line: 5 }, { code: 'a', id: 'z', line: 2 }];
    m.validators.zz2 = () => [{ code: 'a', id: 'a', line: 2 }, { code: 'a', id: 'a', line: 9 }, { code: 'A', id: 'm', line: 2 }];
    const all = m.runValidators([], ['zz1', 'zz2']);
    assert.deepEqual(all, [{ code: 'A', id: 'm', line: 2 }, { code: 'a', id: 'a', line: 2 }, { code: 'a', id: 'z', line: 2 }, { code: 'b', id: 'q', line: 5 }, { code: 'a', id: 'a', line: 9 }]);
    assert.deepEqual(m.runValidators([], ['zz1']).map((p) => p.line), [2, 5]);
    assert.ok(m.validatorNames().includes('zz1'));
    delete m.validators.zz1;
    delete m.validators.zz2;
  }],
  ['summary --format', async (ctx) => {
    const f = ctx.file(L);
    const j = ctx.cli(['summary', f]);
    assert.equal(j.code, 0);
    assert.equal(ctx.cli(['summary', f, '--format', 'json']).out, j.out);
    const t = ctx.cli(['summary', '--format', 'text', f]);
    assert.equal(t.code, 0);
    assert.equal(t.out, 'events: 3\nfirst: 2026-03-01T10:00:00Z\nlast: 2026-03-01T10:00:09Z\nkind build: 2\nkind deploy: 1\ntotal cached: 1\ntotal files: 3\ntotal targets: 6\n');
    assert.equal(ctx.cli(['summary', f, '--format=text']).out, t.out);
    for (const bad of [['--format', 'xml'], ['--format'], ['--format', '']]) {
      const r = ctx.cli(['summary', f, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '');
    }
  }],
  ['summary --only', async (ctx) => {
    const f = ctx.file(L);
    const r = ctx.cli(['summary', '--only', 'build', f]);
    assert.equal(r.code, 0);
    const s = JSON.parse(r.out);
    assert.equal(s.count, 2);
    assert.deepEqual(Object.keys(s.kinds), ['build']);
    assert.deepEqual(s.totals, { cached: 1, targets: 6 });
    const both = ctx.cli(['summary', f, '--only', 'deploy,nothing', '--format', 'text']);
    assert.equal(both.out, 'events: 1\nfirst: 2026-03-01T10:00:00Z\nlast: 2026-03-01T10:00:00Z\nkind deploy: 1\ntotal files: 3\n');
    assert.equal(JSON.parse(ctx.cli(['summary', f, '--only', 'nothing']).out).count, 0);
    for (const bad of [['--only', ''], ['--only', 'build,'], ['--only', ',build'], ['--only']]) {
      const x = ctx.cli(['summary', f, ...bad]);
      assert.equal(x.code, 2, bad.join(' '));
      assert.equal(x.out, '');
    }
  }],
  ['check: with no validators, and the usage errors', async (ctx) => {
    const f = ctx.file(L);
    const reg = await ctx.imp('src/validate/index.js');
    const r = ctx.cli(['check', f, '--strict']);
    assert.equal(r.code, 0);
    if (reg.validatorNames().length === 0) assert.equal(r.out, '');
    const names = reg.validatorNames();
    for (const bad of [['--validators', 'no-such'], ['--validators', ''], ['--validators', `${names[0] ?? 'x'},`], ['--validators'], ['--bogus']]) {
      const x = ctx.cli(['check', f, ...bad]);
      assert.equal(x.code, 2, bad.join(' '));
      assert.equal(x.out, '');
    }
    assert.equal(ctx.cli(['check']).code, 2);
    assert.equal(ctx.cli(['check', '/nonexistent/f']).code, 2);
    const bad = ctx.file(`${L}garbage\n`);
    const s = ctx.cli(['check', bad, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['check', bad]).code, 0);
  }],
  ['counts: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['counts: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['counts: --offset and --limit', async (ctx) => {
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
  ['counts: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['counts: --columns', async (ctx) => {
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
  ['counts: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, `${Math.min(2, rows.length)}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, `${rows.length - 1}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, `{\n  "count": ${rows.length}\n}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\n');
    assert.equal(ctx.cli(['counts', ctx.file(''), ...__BASE, '--count']).out, '0\n');
  }],
  ['counts: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['counts', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['counts: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ["--min","x"], ["--only","a,,b"]];
    for (const bad of bads) {
      const r = ctx.cli(['counts', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['counts']).code, 2);
    assert.equal(ctx.cli(['counts', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['counts', f, f, ...__BASE]).code, 2);
  }],
  ['counts: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['counts', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['counts', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['counts', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['counts', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(`^line ${__FX.length + 1}: bad-json$`, 'm'));
    const s = ctx.cli(['counts', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['counts', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, 0);
  }],
  ['counts: --only and --min', async (ctx) => {
    const all = await __base(ctx);
    assert.deepEqual(all.map((r) => [r.name, r.total, r.kinds]), [['cached', 1, 1], ['calls', 9, 1], ['errors', 1, 1], ['failed', 1, 1], ['files', 8, 1], ['targets', 7, 2]]);
    assert.equal(__go(ctx, ['--min', '2']).out, __render(await __base(ctx, { min: 2 })));
    assert.equal(__go(ctx, ['--only', 'build']).out, __render(await __base(ctx, { only: ['build'] })));
    assert.equal(__go(ctx, ['--only', 'build,deploy', '--min', '3']).out, __render(await __base(ctx, { min: 3, only: ['build', 'deploy'] })));
    assert.equal(__go(ctx, ['--only', 'nothing']).out, '');
  }],
]);

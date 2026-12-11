import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';
import { line as __line } from '../lib/h.mjs';

const T = '2026-03-01T10:00:00Z';
const sorted = (o) => JSON.stringify(Object.keys(o)) === JSON.stringify([...Object.keys(o)].sort());
const L = log(line('a', '2026-03-01T10:00:05Z', 'build', { cached: 1, targets: 4 }), line('b', T, 'deploy', { files: 3 }), line('c', '2026-03-01T10:00:09Z', 'build', { targets: 2 }));
const __FX = [["a","2026-03-01T10:00:00Z","x",{"n":1}],["","2026-03-01T10:00:01Z","x",{}],["b","yesterday","x",{}],["c","2026-03-01T10:00:02Z","x",{"n":-1}],["","nope","x",{}],["d","nope","x",{}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __COLS = [["line","num"],["code","str"]];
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
  return events.errors.filter((e) => !o.code || e.code === o.code);
};
const __base = async (ctx, o = {}) => {
  return __rows(ctx, (await ctx.imp('src/parse.js')).parseLog(__LOG), o);
};
const __go = (ctx, extra, input) => ctx.cli(['errors', ctx.file(__LOG), ...__BASE, ...extra], input);
await runCases('F2.works', [
  ['summarize: counts, first, last, kinds, totals', async (ctx) => {
    const { parseLog } = await ctx.imp('src/parse.js');
    const { summarize } = await ctx.imp('src/summary.js');
    const s = summarize(parseLog(L).events);
    assert.deepEqual(s, { count: 3, first: T, kinds: { build: { count: 2, counts: { cached: 1, targets: 6 } }, deploy: { count: 1, counts: { files: 3 } } }, last: '2026-03-01T10:00:09Z', totals: { cached: 1, files: 3, targets: 6 } });
    assert.ok(sorted(s) && sorted(s.kinds) && sorted(s.totals) && sorted(s.kinds.build.counts));
  }],
  ['summarize: empty, ties on t, unsorted input', async (ctx) => {
    const { summarize } = await ctx.imp('src/summary.js');
    assert.deepEqual(summarize([]), { count: 0, first: null, kinds: {}, last: null, totals: {} });
    const ev = (id, time, line_) => ({ counts: {}, id, kind: 'k', line: line_, t: Date.parse(time), time });
    const s = summarize([ev('a', '2026-03-01T10:00:09Z', 1), ev('b', '2026-03-01T10:00:00.000Z', 2), ev('c', '2026-03-01T10:00:00Z', 3), ev('d', '2026-03-01T10:00:09.000Z', 4)]);
    assert.equal(s.first, '2026-03-01T10:00:00.000Z');
    assert.equal(s.last, '2026-03-01T10:00:09.000Z');
  }],
  ['parseArgs: flags, options, files in any order', async (ctx) => {
    const { parseArgs } = await ctx.imp('src/cli/args.js');
    const spec = { flags: ['strict', 'all'], options: { n: (v) => (/^\d+$/.test(v) ? Number(v) : undefined), name: (v) => v } };
    assert.deepEqual(parseArgs(['f.jsonl'], spec), { files: ['f.jsonl'], opts: {} });
    assert.deepEqual(parseArgs(['--strict', 'f', '--n', '5'], spec), { files: ['f'], opts: { n: 5, strict: true } });
    assert.deepEqual(parseArgs(['--n=7', '--all', 'f', '--name=a=b'], spec), { files: ['f'], opts: { all: true, n: 7, name: 'a=b' } });
    assert.deepEqual(parseArgs(['--n', '1', 'f', '--n', '2'], spec), { files: ['f'], opts: { n: 2 } });
    const r = parseArgs(['--strict', '--n', '1', '--all', '--name', 'z', 'f'], spec);
    assert.deepEqual(Object.keys(r.opts), ['all', 'n', 'name', 'strict']);
  }],
  ['parseArgs: dashes and several files', async (ctx) => {
    const { parseArgs } = await ctx.imp('src/cli/args.js');
    assert.deepEqual(parseArgs(['-'], {}), { files: ['-'], opts: {} });
    assert.deepEqual(parseArgs(['--', '--strict'], { flags: ['strict'] }), { files: ['--strict'], opts: {} });
    assert.deepEqual(parseArgs(['a', 'b'], { files: 2 }), { files: ['a', 'b'], opts: {} });
    assert.deepEqual(parseArgs(['--strict', '--', '-x', 'b'], { flags: ['strict'], files: 2 }), { files: ['-x', 'b'], opts: { strict: true } });
  }],
  ['parseArgs: errors', async (ctx) => {
    const { parseArgs } = await ctx.imp('src/cli/args.js');
    const spec = { flags: ['strict'], options: { n: (v) => (/^\d+$/.test(v) ? Number(v) : undefined) } };
    assert.deepEqual(parseArgs(['f', '--bogus'], spec), { error: 'unknown option --bogus' });
    assert.deepEqual(parseArgs(['f', '-x'], spec), { error: 'unknown option -x' });
    assert.deepEqual(parseArgs(['f', '--n'], spec), { error: 'missing value for --n' });
    assert.deepEqual(parseArgs(['f', '--n', 'x'], spec), { error: 'bad value for --n' });
    assert.deepEqual(parseArgs(['f', '--n=x'], spec), { error: 'bad value for --n' });
    assert.deepEqual(parseArgs([], spec), { error: 'expected 1 file' });
    assert.deepEqual(parseArgs(['a', 'b'], spec), { error: 'expected 1 file' });
    assert.deepEqual(parseArgs(['a'], { files: 2 }), { error: 'expected 2 files' });
    assert.deepEqual(parseArgs(['--bogus', '--n', 'x'], spec), { error: 'unknown option --bogus' });
    assert.deepEqual(parseArgs(['--n', 'x', '--bogus'], spec), { error: 'bad value for --n' });
    assert.deepEqual(parseArgs([], { files: 0 }), { files: [], opts: {} });
  }],
  ['the tool: dispatch, version, refusals', async (ctx) => {
    let r = ctx.cli(['--version']);
    assert.equal(r.code, 0);
    assert.match(r.out, /^evlog \S+\n$/);
    for (const argv of [[], ['Summary'], ['no-such-sub'], ['../x'], ['sum_mary']]) {
      r = ctx.cli(argv);
      assert.equal(r.code, 2, argv.join(' '));
      assert.equal(r.out, '');
      assert.ok(r.err.length > 0);
    }
  }],
  ['summary subcommand: json output, options either side of the file', async (ctx) => {
    const f = ctx.file(L);
    const a = ctx.cli(['summary', f]);
    assert.equal(a.code, 0);
    assert.equal(a.out, `${JSON.stringify(JSON.parse(a.out), null, 2)}\n`);
    assert.equal(JSON.parse(a.out).count, 3);
    assert.equal(ctx.cli(['summary', '--strict', f]).out, a.out);
    assert.equal(ctx.cli(['summary', f, '--strict']).out, a.out);
    assert.equal(ctx.cli(['summary', f, '--strict']).code, 0);
  }],
  ['summary subcommand: standard input and failures', async (ctx) => {
    const a = ctx.cli(['summary', '-'], L);
    assert.equal(a.code, 0);
    assert.equal(JSON.parse(a.out).count, 3);
    const bad = ctx.file(`${L}garbage\n`);
    let r = ctx.cli(['summary', bad, '--strict']);
    assert.equal(r.code, 3);
    assert.equal(r.out, '');
    assert.match(r.err, /^line 4: bad-json$/m);
    r = ctx.cli(['summary', bad]);
    assert.equal(r.code, 0);
    assert.equal(JSON.parse(r.out).count, 3);
    assert.equal(ctx.cli(['summary']).code, 2);
    assert.equal(ctx.cli(['summary', '/nonexistent/f']).code, 2);
    assert.equal(ctx.cli(['summary', bad, '--wat']).code, 2);
    assert.equal(ctx.cli(['summary', bad, '--wat']).out, '');
  }],
  ['the registry of kinds', async (ctx) => {
    const m = await ctx.imp('src/kinds/index.js');
    assert.equal(typeof m.readers, 'object');
    assert.throws(() => m.readKind('no-such-kind', ''), RangeError);
    assert.throws(() => m.readKind('toString', ''), RangeError);
    const names = m.kindNames();
    assert.ok(Array.isArray(names));
    assert.deepEqual(names, [...names].sort());
    assert.deepEqual(names, Object.keys(m.readers).sort());
    for (const n of names) assert.equal(typeof m.readers[n], 'function');
  }],
  ['errors: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['errors: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['errors: --offset and --limit', async (ctx) => {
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
  ['errors: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['errors: --columns', async (ctx) => {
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
  ['errors: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, `${Math.min(2, rows.length)}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, `${rows.length - 1}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, `{\n  "count": ${rows.length}\n}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\n');
    assert.equal(ctx.cli(['errors', ctx.file(''), ...__BASE, '--count']).out, '0\n');
  }],
  ['errors: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['errors', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['errors: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ["--code","nope"], ["--code"]];
    for (const bad of bads) {
      const r = ctx.cli(['errors', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['errors']).code, 2);
    assert.equal(ctx.cli(['errors', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['errors', f, f, ...__BASE]).code, 2);
  }],
  ['errors: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['errors', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['errors', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['errors', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['errors', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(`^line ${__FX.length + 1}: bad-json$`, 'm'));
    const s = ctx.cli(['errors', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['errors', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, 3);
  }],
  ['errors: --code keeps one code', async (ctx) => {
    const rows = await __base(ctx, { code: 'bad-time' });
    assert.deepEqual(rows.map((r) => r.line), [3, 6]);
    assert.equal(__go(ctx, ['--code', 'bad-time']).out, __render(rows));
    assert.equal(__go(ctx, ['--code', 'missing-field']).out, __render(await __base(ctx, { code: 'missing-field' })));
    assert.equal(__go(ctx, ['--code', 'bad-json']).out, '');
    assert.equal(__go(ctx, ['--code=bad-counts', '--sort', 'line', '--desc']).out, __render(await __base(ctx, { code: 'bad-counts' })));
  }],
]);

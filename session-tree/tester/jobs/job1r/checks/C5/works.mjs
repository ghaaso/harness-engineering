import assert from 'node:assert/strict';
import { runCases, ev as evh } from '../lib/h.mjs';
import { line as __line } from '../lib/h.mjs';

const M = 'src/validate/kinds.js';
const ev = (id, time, kind, counts, line) => evh(id, time, kind, counts, line);
const E = [ev('e1', '2026-03-01T10:00:00Z', 'build', {}, 1), ev('e2', '2026-03-01T10:00:01Z', 'deploy', {}, 2), ev('e3', '2026-03-01T10:00:02Z', 'deploy.canary', {}, 3), ev('e4', '2026-03-01T10:00:03Z', 'bulid', {}, 4), ev('e5', '2026-03-01T10:00:04Z', 'request', {}, 5), ev('e6', '2026-03-01T10:00:05Z', 'Request', {}, 6), ev('e7', '2026-03-01T10:00:06Z', 'zzz', {}, 7)];
const __FX = [["e1","2026-03-01T10:00:00Z","build",{}],["e2","2026-03-01T10:00:01Z","deploy",{}],["e3","2026-03-01T10:00:02Z","deploy.canary",{}],["e4","2026-03-01T10:00:03Z","bulid",{}],["e5","2026-03-01T10:00:04Z","request",{}],["e6","2026-03-01T10:00:05Z","Request",{}],["e7","2026-03-01T10:00:06Z","build",{}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __COLS = [["kind","str"],["count","num"],["known","str"]];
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
  const m = await ctx.imp('src/validate/kinds.js');
  const report = m.kindReport(events, o.allowed);
  return Object.entries(report.kinds).map(([kind, v]) => ({ count: v.count, kind, known: v.known ? 'yes' : 'no' })).filter((r) => !o.unknown || r.known === 'no');
};
const __base = async (ctx, o = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  return __rows(ctx, parseLog(__LOG).events, o);
};
const __go = (ctx, extra, input) => ctx.cli(['kind-report', ctx.file(__LOG), ...__BASE, ...extra], input);
await runCases('C5.works', [
  ['KNOWN_KINDS and isKnown', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.KNOWN_KINDS, ['build', 'deploy', 'request']);
    assert.equal(m.isKnown('build'), true);
    assert.equal(m.isKnown('Build'), false);
    assert.equal(m.isKnown('deploy.canary'), false);
    assert.equal(m.isKnown('deploy.canary', ['deploy*']), true);
    assert.equal(m.isKnown('deploy', ['deploy*']), true);
    assert.equal(m.isKnown('depl', ['deploy*']), false);
    assert.equal(m.isKnown('anything', ['*']), true);
    assert.equal(m.isKnown('x', []), false);
    assert.equal(m.isKnown('a*', ['a*']), true);
  }],
  ['checkKinds with the default list', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.checkKinds(E), [{ code: 'unknown-kind', id: 'e3', line: 3 }, { code: 'unknown-kind', id: 'e4', line: 4 }, { code: 'unknown-kind', id: 'e6', line: 6 }, { code: 'unknown-kind', id: 'e7', line: 7 }]);
    assert.deepEqual(m.checkKinds([]), []);
    assert.deepEqual(m.checkKinds([E[0], E[1]]), []);
  }],
  ['checkKinds with a list, sorted by line', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.checkKinds(E, ['deploy*', 'build']).map((p) => p.id), ['e4', 'e5', 'e6', 'e7']);
    assert.deepEqual(m.checkKinds(E, ['*']), []);
    assert.deepEqual(m.checkKinds(E, []).length, 7);
    assert.deepEqual(m.checkKinds([E[6], E[3], E[2]]).map((p) => p.line), [3, 4, 7]);
  }],
  ['unknownKinds', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.unknownKinds(E), ['Request', 'bulid', 'deploy.canary', 'zzz']);
    assert.deepEqual(m.unknownKinds([E[3], E[3], E[3]]), ['bulid']);
    assert.deepEqual(m.unknownKinds(E, ['deploy*']), ['Request', 'build', 'bulid', 'request', 'zzz']);
    assert.deepEqual(m.unknownKinds([]), []);
  }],
  ['suggest', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.suggest('bulid'), 'build');
    assert.equal(m.suggest('Request'), 'request');
    assert.equal(m.suggest('dploy'), 'deploy');
    assert.equal(m.suggest('depoly'), 'deploy');
    assert.equal(m.suggest('deployy'), 'deploy');
    assert.equal(m.suggest('zzz'), null);
    assert.equal(m.suggest('deploy.canary'), null);
    assert.equal(m.suggest('build'), null);
    assert.equal(m.suggest('abx', ['abd', 'abc']), 'abc');
    assert.equal(m.suggest('abx', ['x*', 'abc']), 'abc');
    assert.equal(m.suggest('abx', ['ab*', 'abc']), null);
    assert.equal(m.suggest('abxyz', ['abc']), null);
    assert.equal(m.suggest('x', ['ab*']), null);
    assert.equal(m.suggest('', ['ab']), 'ab');
    assert.equal(m.suggest('ab', ['ab*']), null);
  }],
  ['kindReport', async (ctx) => {
    const m = await ctx.imp(M);
    const r = m.kindReport(E);
    assert.deepEqual(r, { kinds: { Request: { count: 1, known: false }, bulid: { count: 1, known: false }, build: { count: 1, known: true }, deploy: { count: 1, known: true }, 'deploy.canary': { count: 1, known: false }, request: { count: 1, known: true }, zzz: { count: 1, known: false } }, known: 3, unknown: 4 });
    assert.deepEqual(Object.keys(r.kinds), ['Request', 'build', 'bulid', 'deploy', 'deploy.canary', 'request', 'zzz']);
    assert.deepEqual(m.kindReport([]), { kinds: {}, known: 0, unknown: 0 });
    const two = m.kindReport([E[0], E[0], E[3]], ['build']);
    assert.deepEqual(two, { kinds: { bulid: { count: 1, known: false }, build: { count: 2, known: true } }, known: 2, unknown: 1 });
  }],
  ['bad arguments, nothing changed', async (ctx) => {
    const m = await ctx.imp(M);
    for (const bad of [null, undefined, 'x', {}, 5]) {
      assert.throws(() => m.checkKinds(bad), TypeError);
      assert.throws(() => m.unknownKinds(bad), TypeError);
      assert.throws(() => m.kindReport(bad), TypeError);
    }
    for (const bad of [null, 'x', {}, 5, [1], ['a', null]]) {
      assert.throws(() => m.checkKinds(E, bad), TypeError, JSON.stringify(bad));
      assert.throws(() => m.isKnown('x', bad), TypeError);
      assert.throws(() => m.unknownKinds(E, bad), TypeError);
      assert.throws(() => m.kindReport(E, bad), TypeError);
    }
    const copy = JSON.stringify(E);
    const list = ['deploy*'];
    m.checkKinds(E, list);
    m.kindReport(E, list);
    assert.equal(JSON.stringify(E), copy);
    assert.deepEqual(list, ['deploy*']);
  }],
  ['the registry and the check subcommand', async (ctx) => {
    const reg = await ctx.imp('src/validate/index.js');
    const m = await ctx.imp(M);
    assert.ok(reg.validatorNames().includes('kinds'));
    assert.deepEqual(reg.runValidators(E, ['kinds']), m.checkKinds(E));
    const f = ctx.file(E.map((e) => JSON.stringify({ counts: e.counts, id: e.id, kind: e.kind, time: e.time })).join('\n'));
    const r = ctx.cli(['check', f, '--validators', 'kinds']);
    assert.equal(r.code, 0);
    assert.equal(r.out, 'line 3: unknown-kind e3\nline 4: unknown-kind e4\nline 6: unknown-kind e6\nline 7: unknown-kind e7\n');
  }],
  ['kind-report: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['kind-report: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['kind-report: --offset and --limit', async (ctx) => {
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
  ['kind-report: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['kind-report: --columns', async (ctx) => {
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
  ['kind-report: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, `${Math.min(2, rows.length)}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, `${rows.length - 1}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, `${rows.length}\n`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, `{\n  "count": ${rows.length}\n}\n`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\n');
    assert.equal(ctx.cli(['kind-report', ctx.file(''), ...__BASE, '--count']).out, '0\n');
  }],
  ['kind-report: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['kind-report', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['kind-report: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ["--allowed","a,,b"], ["--allowed",""]];
    for (const bad of bads) {
      const r = ctx.cli(['kind-report', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['kind-report']).code, 2);
    assert.equal(ctx.cli(['kind-report', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['kind-report', f, f, ...__BASE]).code, 2);
  }],
  ['kind-report: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['kind-report', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['kind-report', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['kind-report', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['kind-report', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(`^line ${__FX.length + 1}: bad-json$`, 'm'));
    const s = ctx.cli(['kind-report', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['kind-report', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, 0);
  }],
  ['kind-report: --allowed and --unknown', async (ctx) => {
    assert.deepEqual((await __base(ctx)).map((r) => [r.kind, r.count, r.known]), [['Request', 1, 'no'], ['build', 2, 'yes'], ['bulid', 1, 'no'], ['deploy', 1, 'yes'], ['deploy.canary', 1, 'no'], ['request', 1, 'yes']]);
    assert.equal(__go(ctx, ['--unknown']).out, __render(await __base(ctx, { unknown: true })));
    assert.equal((await __base(ctx, { unknown: true })).length, 3);
    assert.equal(__go(ctx, ['--allowed', 'deploy*,build']).out, __render(await __base(ctx, { allowed: ['deploy*', 'build'] })));
    assert.deepEqual((await __base(ctx, { allowed: ['deploy*', 'build'], unknown: true })).map((r) => r.kind), ['Request', 'bulid', 'request']);
    assert.equal(__go(ctx, ['--unknown', '--allowed', '*']).out, '');
  }],
]);

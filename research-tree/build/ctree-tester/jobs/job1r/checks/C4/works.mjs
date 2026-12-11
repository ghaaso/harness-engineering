import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';
import { S0, S1, S2 } from '../lib/summ.mjs';
import { line as __line } from '../lib/h.mjs';

const M = 'src/format/logfmt.js';
const ev = (id, time, kind, counts = {}) => ({ counts, id, kind, line: 1, t: Date.parse(time), time });
const EV = [ev('a', '2026-03-01T10:00:00Z', 'build', { cached: 1, targets: 2 }), ev('b,2', '2026-03-01T10:00:05Z', 'deploy', { files: 3 }), ev('c', '2026-03-01T10:00:09.500Z', 'say "hi"')];
const PR = [{ code: 'duplicate-id', id: 'e1', line: 3 }, { code: 'out-of-order', id: 'a,b', line: 7 }];
const FIELD = [["","\"\""],["a b","\"a b\""],["a=b","\"a=b\""],["x\"y","\"x\\\"y\""],["x\\y","\"x\\\\y\""],["a\nb","\"a\\nb\""],["a\rb","\"a\\rb\""],["abc","abc"],["a,b","a,b"],[5,"5"],["x|y","x|y"],["a\tb","a\tb"]];
const L = log(line('a', '2026-03-01T10:00:05Z', 'build', { cached: 1, targets: 4 }), line('b', '2026-03-01T10:00:00Z', 'deploy', { files: 3 }), line('c', '2026-03-01T10:00:09Z', 'build', { targets: 2 }));
const __FX = [["a","2026-03-01T10:00:00Z","build",{"cached":1,"targets":2}],["b,2","2026-03-01T10:00:05Z","deploy",{"files":3}],["c","2026-03-01T10:00:09.500Z","say \"hi\"",{}],["d","2026-03-01T10:00:10Z","build",{"targets":5}],["e","2026-03-01T10:00:11Z","deploy",{"failed":1,"files":4}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __want = async (ctx, what, { only, validators } = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  const { summarize } = await ctx.imp('src/summary.js');
  const { runValidators } = await ctx.imp('src/validate/index.js');
  const f = await ctx.imp('src/format/logfmt.js');
  let events = parseLog(__LOG).events;
  if (only) events = events.filter((e) => only.includes(e.kind));
  if (what === 'events') return f.formatLogfmtEvents(events);
  if (what === 'problems') return f.formatLogfmtProblems(runValidators(events, validators));
  return f.formatLogfmt(summarize(events));
};
const __go = (ctx, extra, input) => ctx.cli(['export-logfmt', ctx.file(__LOG), ...extra], input);
await runCases('C4.works', [
  ['logfmtValue: quoting and escaping', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [v, want] of FIELD) assert.equal(m.logfmtValue(v), want, JSON.stringify(v));
  }],
  ['formatLogfmt: kinds, names, totals', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.formatLogfmt(S1), "kind=build count=2 cached=3 targets=9\nkind=deploy count=3 failed=1 files=7\nkind=* count=5 first=2026-03-01T10:00:00Z last=2026-03-01T10:09:00Z cached=3 failed=1 files=7 targets=9\n");
  }],
  ['formatLogfmt: an empty summary', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.formatLogfmt(S0), "kind=* count=0 first=- last=-\n");
  }],
  ['formatLogfmt: awkward names, sorted by plain comparison', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.formatLogfmt(S2), "kind=a,b count=1 x|y=2\nkind=\"say \\\"hi\\\"\" count=1 n=1\nkind=\"sp ace\" count=1 n=4 x|y=5\nkind=* count=3 first=2026-03-01T10:00:00Z last=2026-03-01T10:00:09Z n=5 x|y=7\n");
    const rev = { count: 2, first: 'f', kinds: { z: { count: 1, counts: { b: 1 } }, a: { count: 1, counts: { y: 2, a: 1 } } }, last: 'l', totals: { y: 2, b: 1, a: 1 } };
    const out = m.formatLogfmt(rev);
    assert.ok(out.indexOf('a') < out.indexOf('z'));
    assert.ok(out.endsWith('\n'));
  }],
  ['formatLogfmt: the summary is not changed', async (ctx) => {
    const m = await ctx.imp(M);
    const copy = JSON.stringify(S2);
    m.formatLogfmt(S2);
    assert.equal(JSON.stringify(S2), copy);
    assert.equal(m.formatLogfmt(S1), m.formatLogfmt(JSON.parse(JSON.stringify(S1))));
  }],
  ['formatLogfmtEvents: one line for each event', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.formatLogfmtEvents(EV), "id=a time=2026-03-01T10:00:00Z kind=build cached=1 targets=2\nid=b,2 time=2026-03-01T10:00:05Z kind=deploy files=3\nid=c time=2026-03-01T10:00:09.500Z kind=\"say \\\"hi\\\"\"\n");
  }],
  ['formatLogfmtEvents: no events, no names, order as given', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.formatLogfmtEvents([]), "");
    assert.equal(m.formatLogfmtEvents([ev('a', '2026-03-01T10:00:00Z', 'x')]), "id=a time=2026-03-01T10:00:00Z kind=x\n");
    assert.equal(m.formatLogfmtEvents([EV[2], EV[0]]).split('\n').length, m.formatLogfmtEvents([EV[0], EV[2]]).split('\n').length);
    assert.notEqual(m.formatLogfmtEvents([EV[2], EV[0]]), m.formatLogfmtEvents([EV[0], EV[2]]));
  }],
  ['formatLogfmtProblems: one line for each problem', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.formatLogfmtProblems(PR), "line=3 code=duplicate-id id=e1\nline=7 code=out-of-order id=a,b\n");
    assert.equal(m.formatLogfmtProblems([]), "");
    assert.equal(m.formatLogfmtProblems([PR[1], PR[0]]).startsWith(m.formatLogfmtProblems([PR[1]]).slice(0, 12)), true);
  }],
  ['the registry: formats lists it and summary --format uses it', async (ctx) => {
    const reg = await ctx.imp('src/format/index.js');
    const m = await ctx.imp(M);
    assert.ok(reg.formatNames().includes('logfmt'));
    assert.equal(reg.formats['logfmt'], m.formatLogfmt);
    assert.equal(reg.formatWith('logfmt', S1), m.formatLogfmt(S1));
    const f = ctx.file(L);
    const json = JSON.parse(ctx.cli(['summary', f]).out);
    const r = ctx.cli(['summary', f, '--format', 'logfmt']);
    assert.equal(r.code, 0);
    assert.equal(r.out, m.formatLogfmt(json));
    assert.equal(ctx.cli(['summary', '--format', 'logfmt', f, '--only', 'deploy']).code, 0);
  }],
  ['export-logfmt: the summary form by default', async (ctx) => {
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, await __want(ctx, 'summary'));
    assert.equal(__go(ctx, ['--what', 'summary']).out, r.out);
    assert.ok(r.out.includes('say "hi"') || r.out.includes('say \\"hi\\"') || r.out.includes('say ""hi""'));
    assert.equal(r.err, '');
  }],
  ['export-logfmt: --what events', async (ctx) => {
    const r = __go(ctx, ['--what', 'events']);
    assert.equal(r.code, 0);
    assert.equal(r.out, await __want(ctx, 'events'));
    assert.equal(ctx.cli(['export-logfmt', '--what=events', ctx.file(__LOG)]).out, r.out);
    assert.ok(r.out.split('\n').length >= 6);
  }],
  ['export-logfmt: --what problems and --validators', async (ctx) => {
    const reg = await ctx.imp('src/validate/index.js');
    const r = __go(ctx, ['--what', 'problems']);
    assert.equal(r.code, 0);
    assert.equal(r.out, await __want(ctx, 'problems'));
    for (const name of reg.validatorNames()) {
      assert.equal(__go(ctx, ['--what', 'problems', '--validators', name]).out, await __want(ctx, 'problems', { validators: [name] }), name);
    }
    const all = reg.validatorNames();
    if (all.length > 0) assert.equal(__go(ctx, ['--validators', all.join(','), '--what', 'problems']).out, await __want(ctx, 'problems', { validators: all }));
  }],
  ['export-logfmt: --only', async (ctx) => {
    assert.equal(__go(ctx, ['--only', 'build']).out, await __want(ctx, 'summary', { only: ['build'] }));
    assert.equal(__go(ctx, ['--only', 'build,deploy', '--what', 'events']).out, await __want(ctx, 'events', { only: ['build', 'deploy'] }));
    assert.equal(__go(ctx, ['--only', 'nothing']).out, await __want(ctx, 'summary', { only: ['nothing'] }));
    assert.equal(__go(ctx, ['--what', 'problems', '--only', 'deploy']).out, await __want(ctx, 'problems', { only: ['deploy'] }));
    assert.notEqual(__go(ctx, ['--only', 'build']).out, __go(ctx, []).out);
  }],
  ['export-logfmt: standard input and options either side', async (ctx) => {
    const want = await __want(ctx, 'events');
    assert.equal(ctx.cli(['export-logfmt', '-', '--what', 'events'], __LOG).out, want);
    assert.equal(ctx.cli(['export-logfmt', '--what', 'events', '-'], __LOG).out, want);
    assert.equal(ctx.cli(['export-logfmt', '--strict', ctx.file(__LOG), '--what', 'events']).out, want);
  }],
  ['export-logfmt: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    for (const bad of [['--what', 'xml'], ['--what'], ['--only', ''], ['--only', 'a,,b'], ['--only'], ['--validators', 'no-such', '--what', 'problems'], ['--validators', '', '--what', 'problems'], ['--validators', 'no-such'], ['--bogus']]) {
      const r = ctx.cli(['export-logfmt', f, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    const reg = await ctx.imp('src/validate/index.js');
    if (reg.validatorNames().length > 0) assert.equal(ctx.cli(['export-logfmt', f, '--validators', reg.validatorNames()[0]]).code, 2);
    assert.equal(ctx.cli(['export-logfmt']).code, 2);
    assert.equal(ctx.cli(['export-logfmt', '/nonexistent/f']).code, 2);
    assert.equal(ctx.cli(['export-logfmt', f, f]).code, 2);
  }],
  ['export-logfmt: invalid lines and --strict', async (ctx) => {
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['export-logfmt', g]);
    assert.equal(r.code, 0);
    assert.equal(r.out, await __want(ctx, 'summary'));
    assert.match(r.err, /^line 6: bad-json$/m);
    const s = ctx.cli(['export-logfmt', g, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['export-logfmt', ctx.file(__LOG), '--strict']).code, 0);
    assert.equal(typeof ctx.cli(['export-logfmt', ctx.file('')]).out, 'string');
  }],
]);

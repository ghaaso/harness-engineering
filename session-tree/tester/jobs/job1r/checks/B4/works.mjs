import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';
import { S0, S1, S2 } from '../lib/summ.mjs';
import { line as __line } from '../lib/h.mjs';

const M = 'src/format/markdown.js';
const ev = (id, time, kind, counts = {}) => ({ counts, id, kind, line: 1, t: Date.parse(time), time });
const EV = [ev('a', '2026-03-01T10:00:00Z', 'build', { cached: 1, targets: 2 }), ev('b,2', '2026-03-01T10:00:05Z', 'deploy', { files: 3 }), ev('c', '2026-03-01T10:00:09.500Z', 'say "hi"')];
const PR = [{ code: 'duplicate-id', id: 'e1', line: 3 }, { code: 'out-of-order', id: 'a,b', line: 7 }];
const FIELD = [["x|y","x\\|y"],["a\nb","a b"],["a\r\nb","a b"],["a\rb","a b"],["a\n\nb","a  b"],["plain","plain"],["",""],[5,"5"],["a,b","a,b"],["say \"hi\"","say \"hi\""],["||","\\|\\|"]];
const L = log(line('a', '2026-03-01T10:00:05Z', 'build', { cached: 1, targets: 4 }), line('b', '2026-03-01T10:00:00Z', 'deploy', { files: 3 }), line('c', '2026-03-01T10:00:09Z', 'build', { targets: 2 }));
const __FX = [["a","2026-03-01T10:00:00Z","build",{"cached":1,"targets":2}],["b,2","2026-03-01T10:00:05Z","deploy",{"files":3}],["c","2026-03-01T10:00:09.500Z","say \"hi\"",{}],["d","2026-03-01T10:00:10Z","build",{"targets":5}],["e","2026-03-01T10:00:11Z","deploy",{"failed":1,"files":4}]];
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\n') + '\n';
const __want = async (ctx, what, { only, validators } = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  const { summarize } = await ctx.imp('src/summary.js');
  const { runValidators } = await ctx.imp('src/validate/index.js');
  const f = await ctx.imp('src/format/markdown.js');
  let events = parseLog(__LOG).events;
  if (only) events = events.filter((e) => only.includes(e.kind));
  if (what === 'events') return f.formatMarkdownEvents(events);
  if (what === 'problems') return f.formatMarkdownProblems(runValidators(events, validators));
  return f.formatMarkdown(summarize(events));
};
const __go = (ctx, extra, input) => ctx.cli(['export-markdown', ctx.file(__LOG), ...extra], input);
await runCases('B4.works', [
  ['mdCell: quoting and escaping', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [v, want] of FIELD) assert.equal(m.mdCell(v), want, JSON.stringify(v));
  }],
  ['formatMarkdown: kinds, names, totals', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.formatMarkdown(S1), "| kind | count | cached | failed | files | targets |\n| --- | ---: | ---: | ---: | ---: | ---: |\n| build | 2 | 3 | 0 | 0 | 9 |\n| deploy | 3 | 0 | 1 | 7 | 0 |\n| **all** | 5 | 3 | 1 | 7 | 9 |\n");
  }],
  ['formatMarkdown: an empty summary', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.formatMarkdown(S0), "| kind | count |\n| --- | ---: |\n| **all** | 0 |\n");
  }],
  ['formatMarkdown: awkward names, sorted by plain comparison', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.formatMarkdown(S2), "| kind | count | n | x\\|y |\n| --- | ---: | ---: | ---: |\n| a,b | 1 | 0 | 2 |\n| say \"hi\" | 1 | 1 | 0 |\n| sp ace | 1 | 4 | 5 |\n| **all** | 3 | 5 | 7 |\n");
    const rev = { count: 2, first: 'f', kinds: { z: { count: 1, counts: { b: 1 } }, a: { count: 1, counts: { y: 2, a: 1 } } }, last: 'l', totals: { y: 2, b: 1, a: 1 } };
    const out = m.formatMarkdown(rev);
    assert.ok(out.indexOf('a') < out.indexOf('z'));
    assert.ok(out.endsWith('\n'));
  }],
  ['formatMarkdown: the summary is not changed', async (ctx) => {
    const m = await ctx.imp(M);
    const copy = JSON.stringify(S2);
    m.formatMarkdown(S2);
    assert.equal(JSON.stringify(S2), copy);
    assert.equal(m.formatMarkdown(S1), m.formatMarkdown(JSON.parse(JSON.stringify(S1))));
  }],
  ['formatMarkdownEvents: one line for each event', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.formatMarkdownEvents(EV), "| id | time | kind | cached | files | targets |\n| --- | --- | --- | ---: | ---: | ---: |\n| a | 2026-03-01T10:00:00Z | build | 1 | 0 | 2 |\n| b,2 | 2026-03-01T10:00:05Z | deploy | 0 | 3 | 0 |\n| c | 2026-03-01T10:00:09.500Z | say \"hi\" | 0 | 0 | 0 |\n");
  }],
  ['formatMarkdownEvents: no events, no names, order as given', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.formatMarkdownEvents([]), "| id | time | kind |\n| --- | --- | --- |\n");
    assert.equal(m.formatMarkdownEvents([ev('a', '2026-03-01T10:00:00Z', 'x')]), "| id | time | kind |\n| --- | --- | --- |\n| a | 2026-03-01T10:00:00Z | x |\n");
    assert.equal(m.formatMarkdownEvents([EV[2], EV[0]]).split('\n').length, m.formatMarkdownEvents([EV[0], EV[2]]).split('\n').length);
    assert.notEqual(m.formatMarkdownEvents([EV[2], EV[0]]), m.formatMarkdownEvents([EV[0], EV[2]]));
  }],
  ['formatMarkdownProblems: one line for each problem', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.formatMarkdownProblems(PR), "| line | code | id |\n| ---: | --- | --- |\n| 3 | duplicate-id | e1 |\n| 7 | out-of-order | a,b |\n");
    assert.equal(m.formatMarkdownProblems([]), "| line | code | id |\n| ---: | --- | --- |\n");
    assert.equal(m.formatMarkdownProblems([PR[1], PR[0]]).startsWith(m.formatMarkdownProblems([PR[1]]).slice(0, 12)), true);
  }],
  ['the registry: formats lists it and summary --format uses it', async (ctx) => {
    const reg = await ctx.imp('src/format/index.js');
    const m = await ctx.imp(M);
    assert.ok(reg.formatNames().includes('markdown'));
    assert.equal(reg.formats['markdown'], m.formatMarkdown);
    assert.equal(reg.formatWith('markdown', S1), m.formatMarkdown(S1));
    const f = ctx.file(L);
    const json = JSON.parse(ctx.cli(['summary', f]).out);
    const r = ctx.cli(['summary', f, '--format', 'markdown']);
    assert.equal(r.code, 0);
    assert.equal(r.out, m.formatMarkdown(json));
    assert.equal(ctx.cli(['summary', '--format', 'markdown', f, '--only', 'deploy']).code, 0);
  }],
  ['export-markdown: the summary form by default', async (ctx) => {
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, await __want(ctx, 'summary'));
    assert.equal(__go(ctx, ['--what', 'summary']).out, r.out);
    assert.ok(r.out.includes('say "hi"') || r.out.includes('say \\"hi\\"') || r.out.includes('say ""hi""'));
    assert.equal(r.err, '');
  }],
  ['export-markdown: --what events', async (ctx) => {
    const r = __go(ctx, ['--what', 'events']);
    assert.equal(r.code, 0);
    assert.equal(r.out, await __want(ctx, 'events'));
    assert.equal(ctx.cli(['export-markdown', '--what=events', ctx.file(__LOG)]).out, r.out);
    assert.ok(r.out.split('\n').length >= 6);
  }],
  ['export-markdown: --what problems and --validators', async (ctx) => {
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
  ['export-markdown: --only', async (ctx) => {
    assert.equal(__go(ctx, ['--only', 'build']).out, await __want(ctx, 'summary', { only: ['build'] }));
    assert.equal(__go(ctx, ['--only', 'build,deploy', '--what', 'events']).out, await __want(ctx, 'events', { only: ['build', 'deploy'] }));
    assert.equal(__go(ctx, ['--only', 'nothing']).out, await __want(ctx, 'summary', { only: ['nothing'] }));
    assert.equal(__go(ctx, ['--what', 'problems', '--only', 'deploy']).out, await __want(ctx, 'problems', { only: ['deploy'] }));
    assert.notEqual(__go(ctx, ['--only', 'build']).out, __go(ctx, []).out);
  }],
  ['export-markdown: standard input and options either side', async (ctx) => {
    const want = await __want(ctx, 'events');
    assert.equal(ctx.cli(['export-markdown', '-', '--what', 'events'], __LOG).out, want);
    assert.equal(ctx.cli(['export-markdown', '--what', 'events', '-'], __LOG).out, want);
    assert.equal(ctx.cli(['export-markdown', '--strict', ctx.file(__LOG), '--what', 'events']).out, want);
  }],
  ['export-markdown: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    for (const bad of [['--what', 'xml'], ['--what'], ['--only', ''], ['--only', 'a,,b'], ['--only'], ['--validators', 'no-such', '--what', 'problems'], ['--validators', '', '--what', 'problems'], ['--validators', 'no-such'], ['--bogus']]) {
      const r = ctx.cli(['export-markdown', f, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    const reg = await ctx.imp('src/validate/index.js');
    if (reg.validatorNames().length > 0) assert.equal(ctx.cli(['export-markdown', f, '--validators', reg.validatorNames()[0]]).code, 2);
    assert.equal(ctx.cli(['export-markdown']).code, 2);
    assert.equal(ctx.cli(['export-markdown', '/nonexistent/f']).code, 2);
    assert.equal(ctx.cli(['export-markdown', f, f]).code, 2);
  }],
  ['export-markdown: invalid lines and --strict', async (ctx) => {
    const g = ctx.file(`${__LOG}not json\n`);
    const r = ctx.cli(['export-markdown', g]);
    assert.equal(r.code, 0);
    assert.equal(r.out, await __want(ctx, 'summary'));
    assert.match(r.err, /^line 6: bad-json$/m);
    const s = ctx.cli(['export-markdown', g, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['export-markdown', ctx.file(__LOG), '--strict']).code, 0);
    assert.equal(typeof ctx.cli(['export-markdown', ctx.file('')]).out, 'string');
  }],
]);

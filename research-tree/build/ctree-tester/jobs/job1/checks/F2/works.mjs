import assert from 'node:assert/strict';
import { runCases, line, log, ev } from '../lib/h.mjs';

const sample = log(
  line('e1', '2026-03-01T10:00:10Z', 'deploy', { files: 3, failed: 1 }),
  line('e2', '2026-03-01T10:00:00Z', 'build', { targets: 8 }),
  line('e3', '2026-03-01T10:00:30Z', 'deploy', { files: 2 }),
);
const expected = {
  count: 3,
  first: '2026-03-01T10:00:00Z',
  kinds: { build: { count: 1, counts: { targets: 8 } }, deploy: { count: 2, counts: { failed: 1, files: 5 } } },
  last: '2026-03-01T10:00:30Z',
  totals: { failed: 1, files: 5, targets: 8 },
};
await runCases('F2.works', [
  ['summarize an empty list', async (ctx) => {
    const { summarize } = await ctx.imp('src/summary.js');
    assert.deepEqual(summarize([]), { count: 0, first: null, kinds: {}, last: null, totals: {} });
  }],
  ['summarize events', async (ctx) => {
    const { summarize } = await ctx.imp('src/summary.js');
    const { parseLog } = await ctx.imp('src/parse.js');
    assert.deepEqual(summarize(parseLog(sample).events), expected);
  }],
  ['first and last go by time, not by position', async (ctx) => {
    const { summarize } = await ctx.imp('src/summary.js');
    const s = summarize([ev('a', '2026-03-01T10:00:05Z', 'x'), ev('b', '2026-03-01T10:00:01Z', 'x'), ev('c', '2026-03-01T10:00:03Z', 'x')]);
    assert.equal(s.first, '2026-03-01T10:00:01Z');
    assert.equal(s.last, '2026-03-01T10:00:05Z');
  }],
  ['the summary subcommand prints the summary as json', async (ctx) => {
    const r = ctx.cli(['summary', ctx.file(sample)]);
    assert.equal(r.code, 0);
    assert.deepEqual(JSON.parse(r.out), expected);
    assert.equal(r.out, `${JSON.stringify(expected, null, 2)}\n`);
  }],
  ['standard input with a dash', async (ctx) => {
    const r = ctx.cli(['summary', '-'], sample);
    assert.equal(r.code, 0);
    assert.deepEqual(JSON.parse(r.out), expected);
  }],
  ['bad lines do not stop the summary', async (ctx) => {
    const r = ctx.cli(['summary', ctx.file(`${sample}garbage\n`)]);
    assert.equal(r.code, 0);
    assert.equal(JSON.parse(r.out).count, 3);
  }],
  ['unknown subcommand is a usage error', async (ctx) => {
    const r = ctx.cli(['nosuchthing', 'x']);
    assert.equal(r.code, 2);
    assert.equal(r.out, '');
  }],
]);

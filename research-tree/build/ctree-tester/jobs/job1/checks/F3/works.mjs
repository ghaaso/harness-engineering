import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';

const sample = log(
  line('e1', '2026-03-01T10:00:10Z', 'deploy', { files: 3, failed: 1 }),
  line('e2', '2026-03-01T10:00:00Z', 'build', { targets: 8 }),
  line('e3', '2026-03-01T10:00:30Z', 'deploy', { files: 2 }),
);
const text = 'events: 3\nfirst: 2026-03-01T10:00:00Z\nlast: 2026-03-01T10:00:30Z\nkind build: 1\nkind deploy: 2\ntotal failed: 1\ntotal files: 5\ntotal targets: 8\n';
await runCases('F3.works', [
  ['formatText of a summary', async (ctx) => {
    const { formatText } = await ctx.imp('src/format/text.js');
    const { summarize } = await ctx.imp('src/summary.js');
    const { parseLog } = await ctx.imp('src/parse.js');
    assert.equal(formatText(summarize(parseLog(sample).events)), text);
  }],
  ['formatText of an empty summary', async (ctx) => {
    const { formatText } = await ctx.imp('src/format/text.js');
    assert.equal(formatText({ count: 0, first: null, kinds: {}, last: null, totals: {} }), 'events: 0\nfirst: -\nlast: -\n');
  }],
  ['--format text', async (ctx) => {
    const r = ctx.cli(['summary', ctx.file(sample), '--format', 'text']);
    assert.equal(r.code, 0);
    assert.equal(r.out, text);
  }],
  ['--format json and the default are the same', async (ctx) => {
    const f = ctx.file(sample);
    const a = ctx.cli(['summary', f]);
    const b = ctx.cli(['summary', '--format', 'json', f]);
    assert.equal(a.code, 0);
    assert.equal(a.out, b.out);
    assert.equal(JSON.parse(a.out).count, 3);
  }],
  ['an unknown format is a usage error', async (ctx) => {
    const r = ctx.cli(['summary', ctx.file(sample), '--format', 'xml']);
    assert.equal(r.code, 2);
    assert.equal(r.out, '');
  }],
]);

import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';

const T = (s) => `2026-03-01T10:00:${s}Z`;
const data = log(
  line('d', T('05'), 'build'), line('a', T('02'), 'deploy'), line('c', T('05'), 'deploy'), line('b', T('01'), 'build'),
  line('e', T('09'), 'request'), 'junk',
);
await runCases('B6.works', [
  ['ids by time then id', async (ctx) => {
    const r = ctx.cli(['ids', ctx.file(data)]);
    assert.equal(r.code, 0);
    assert.equal(r.out, 'b\na\nc\nd\ne\n');
  }],
  ['--kind', async (ctx) => {
    assert.equal(ctx.cli(['ids', ctx.file(data), '--kind', 'build']).out, 'b\nd\n');
    assert.equal(ctx.cli(['ids', ctx.file(data), '--kind', 'none']).out, '');
  }],
  ['--limit', async (ctx) => {
    assert.equal(ctx.cli(['ids', ctx.file(data), '--limit', '2']).out, 'b\na\n');
    assert.equal(ctx.cli(['ids', ctx.file(data), '--limit', '99']).out, 'b\na\nc\nd\ne\n');
  }],
  ['--kind and --limit together, options before the file', async (ctx) => {
    assert.equal(ctx.cli(['ids', '--limit', '1', '--kind', 'deploy', ctx.file(data)]).out, 'a\n');
  }],
  ['standard input', async (ctx) => {
    assert.equal(ctx.cli(['ids', '-', '--limit', '1'], data).out, 'b\n');
  }],
]);

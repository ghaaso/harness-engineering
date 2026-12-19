import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';

const T = (s) => `2026-03-01T10:00:${s}Z`;
const data = log(
  line('1', T('01'), 'build'), line('2', T('02'), 'deploy'), line('3', T('03'), 'build'), line('4', T('04'), 'request'),
  line('5', T('05'), 'deploy'), line('6', T('06'), 'build'), line('7', T('07'), 'alpha'), 'junk',
);
await runCases('A6.works', [
  ['kinds by count, then by name', async (ctx) => {
    const r = ctx.cli(['kinds', ctx.file(data)]);
    assert.equal(r.code, 0);
    assert.equal(r.out, 'build\t3\ndeploy\t2\nalpha\t1\nrequest\t1\n');
  }],
  ['--min hides the rare ones', async (ctx) => {
    const r = ctx.cli(['kinds', ctx.file(data), '--min', '2']);
    assert.equal(r.code, 0);
    assert.equal(r.out, 'build\t3\ndeploy\t2\n');
    assert.equal(ctx.cli(['kinds', '--min', '3', ctx.file(data)]).out, 'build\t3\n');
    assert.equal(ctx.cli(['kinds', ctx.file(data), '--min', '9']).out, '');
  }],
  ['an empty log prints nothing', async (ctx) => {
    const r = ctx.cli(['kinds', ctx.file('')]);
    assert.equal(r.code, 0);
    assert.equal(r.out, '');
  }],
  ['standard input', async (ctx) => {
    const r = ctx.cli(['kinds', '-'], data);
    assert.equal(r.out, 'build\t3\ndeploy\t2\nalpha\t1\nrequest\t1\n');
  }],
]);

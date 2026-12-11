import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';

const T = (s) => `2026-03-01T10:00:${s}Z`;
const data = log(line('1', T('10'), 'build'), line('2', T('00'), 'deploy'), line('3', T('04.500'), 'build'), line('4', T('30'), 'deploy'), 'junk');
const json = (o) => `${JSON.stringify(o, null, 2)}\n`;
await runCases('C6.works', [
  ['the span of the whole log', async (ctx) => {
    const r = ctx.cli(['span', ctx.file(data)]);
    assert.equal(r.code, 0);
    assert.equal(r.out, json({ first: T('00'), last: T('30'), ms: 30000 }));
  }],
  ['an empty log', async (ctx) => {
    const r = ctx.cli(['span', ctx.file('')]);
    assert.equal(r.code, 0);
    assert.equal(r.out, json({ first: null, last: null, ms: 0 }));
  }],
  ['--by-kind', async (ctx) => {
    const r = ctx.cli(['span', ctx.file(data), '--by-kind']);
    assert.equal(r.code, 0);
    assert.equal(r.out, json({ build: { first: T('04.500'), last: T('10'), ms: 5500 }, deploy: { first: T('00'), last: T('30'), ms: 30000 } }));
  }],
  ['--by-kind on an empty log, and with one event', async (ctx) => {
    assert.equal(ctx.cli(['span', '--by-kind', ctx.file('')]).out, json({}));
    assert.equal(ctx.cli(['span', ctx.file(line('1', T('10'), 'x') + '\n'), '--by-kind']).out, json({ x: { first: T('10'), last: T('10'), ms: 0 } }));
  }],
  ['standard input', async (ctx) => {
    assert.equal(ctx.cli(['span', '-'], data).out, json({ first: T('00'), last: T('30'), ms: 30000 }));
  }],
]);

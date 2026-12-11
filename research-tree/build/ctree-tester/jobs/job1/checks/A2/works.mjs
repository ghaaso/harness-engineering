import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';

const T = '2026-03-01T10:00:00Z';
const events = [ev('1', T, 'deploy'), ev('2', T, 'deploy.web'), ev('3', T, 'build'), ev('4', T, 'deploy.api.v2'), ev('5', T, 'request')];
const ids = (l) => l.map((e) => e.id).join('');
await runCases('A2.works', [
  ['no options keeps everything', async (ctx) => {
    const { filterByKind } = await ctx.imp('src/filters/by-kind.js');
    assert.equal(ids(filterByKind(events)), '12345');
    assert.equal(ids(filterByKind(events, {})), '12345');
    assert.equal(ids(filterByKind(events, { include: [] })), '12345');
  }],
  ['include exact kinds', async (ctx) => {
    const { filterByKind } = await ctx.imp('src/filters/by-kind.js');
    assert.equal(ids(filterByKind(events, { include: ['build', 'request'] })), '35');
    assert.equal(ids(filterByKind(events, { include: ['deploy'] })), '1');
  }],
  ['a pattern ending in .* matches kinds below it, not the kind itself', async (ctx) => {
    const { filterByKind } = await ctx.imp('src/filters/by-kind.js');
    assert.equal(ids(filterByKind(events, { include: ['deploy.*'] })), '24');
    assert.equal(ids(filterByKind(events, { include: ['deploy.*', 'build'] })), '234');
  }],
  ['exclude, and exclusion wins', async (ctx) => {
    const { filterByKind } = await ctx.imp('src/filters/by-kind.js');
    assert.equal(ids(filterByKind(events, { exclude: ['deploy.*'] })), '135');
    assert.equal(ids(filterByKind(events, { include: ['deploy.*', 'build'], exclude: ['deploy.web', 'build'] })), '4');
  }],
  ['input order is kept and the input is not changed', async (ctx) => {
    const { filterByKind } = await ctx.imp('src/filters/by-kind.js');
    const copy = [...events];
    const out = filterByKind(events, { include: ['request', 'deploy'] });
    assert.equal(ids(out), '15');
    assert.deepEqual(events, copy);
    assert.notEqual(out, events);
  }],
]);

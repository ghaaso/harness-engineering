import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';

const R = (ctx) => ctx.imp('src/agg/rate.js');
await runCases('C3.works', [
  ['rate over the span', async (ctx) => {
    const { rate } = await R(ctx);
    const r = rate([ev('a', '2026-03-01T10:00:00Z', 'x', { n: 5 }), ev('b', '2026-03-01T10:00:20Z', 'x', { n: 15 })], { name: 'n' });
    assert.deepEqual(r, { name: 'n', perSecond: 1, spanMs: 20000, total: 20 });
  }],
  ['rounded to three places', async (ctx) => {
    const { rate } = await R(ctx);
    const r = rate([ev('a', '2026-03-01T10:00:00Z', 'x', { n: 1 }), ev('b', '2026-03-01T10:00:03Z', 'x', { n: 1 })], { name: 'n' });
    assert.equal(r.perSecond, 0.667);
  }],
  ['the span is first to last by time, whatever the order', async (ctx) => {
    const { rate } = await R(ctx);
    const r = rate([ev('b', '2026-03-01T10:00:10Z', 'x', { n: 1 }), ev('a', '2026-03-01T10:00:00Z', 'x', { n: 1 }), ev('c', '2026-03-01T10:00:04Z', 'x', { n: 3 })], { name: 'n' });
    assert.equal(r.spanMs, 10000);
    assert.equal(r.perSecond, 0.5);
  }],
  ['one event, same times and no events give a null rate', async (ctx) => {
    const { rate } = await R(ctx);
    assert.deepEqual(rate([ev('a', '2026-03-01T10:00:00Z', 'x', { n: 4 })], { name: 'n' }), { name: 'n', perSecond: null, spanMs: 0, total: 4 });
    assert.deepEqual(rate([ev('a', '2026-03-01T10:00:00Z', 'x', { n: 4 }), ev('b', '2026-03-01T10:00:00Z', 'x', { n: 1 })], { name: 'n' }), { name: 'n', perSecond: null, spanMs: 0, total: 5 });
    assert.deepEqual(rate([], { name: 'n' }), { name: 'n', perSecond: null, spanMs: 0, total: 0 });
  }],
  ['a missing count counts as zero; the span still uses every event', async (ctx) => {
    const { rate } = await R(ctx);
    const r = rate([ev('a', '2026-03-01T10:00:00Z', 'x', { n: 4 }), ev('b', '2026-03-01T10:00:08Z', 'x', {})], { name: 'n' });
    assert.deepEqual(r, { name: 'n', perSecond: 0.5, spanMs: 8000, total: 4 });
  }],
  ['name is required', async (ctx) => {
    const { rate } = await R(ctx);
    for (const o of [undefined, {}, { name: '' }]) assert.throws(() => rate([], o), TypeError);
  }],
]);

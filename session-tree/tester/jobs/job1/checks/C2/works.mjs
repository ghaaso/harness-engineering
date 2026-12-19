import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';

const T = '2026-03-01T10:00:00Z';
const events = [ev('1', T, 'x', { n: 0 }), ev('2', T, 'x', { n: 3 }), ev('3', T, 'x', {}), ev('4', T, 'x', { n: 10 }), ev('5', T, 'x', { m: 4 })];
const ids = (l) => l.map((e) => e.id).join('');
const F = (ctx) => ctx.imp('src/filters/by-count.js');
await runCases('C2.works', [
  ['min is inclusive', async (ctx) => {
    const { filterByCount } = await F(ctx);
    assert.equal(ids(filterByCount(events, { name: 'n', min: 3 })), '24');
  }],
  ['max is inclusive', async (ctx) => {
    const { filterByCount } = await F(ctx);
    assert.equal(ids(filterByCount(events, { name: 'n', max: 3 })), '1235');
  }],
  ['a missing count counts as zero', async (ctx) => {
    const { filterByCount } = await F(ctx);
    assert.equal(ids(filterByCount(events, { name: 'n', max: 0 })), '135');
    assert.equal(ids(filterByCount(events, { name: 'n', min: 0 })), '12345');
    assert.equal(ids(filterByCount(events, { name: 'n', min: 1 })), '24');
  }],
  ['both bounds, and neither', async (ctx) => {
    const { filterByCount } = await F(ctx);
    assert.equal(ids(filterByCount(events, { name: 'n', min: 1, max: 9 })), '2');
    assert.equal(ids(filterByCount(events, { name: 'm' })), '12345');
  }],
  ['name is required', async (ctx) => {
    const { filterByCount } = await F(ctx);
    for (const o of [undefined, {}, { name: '' }, { name: 5 }]) assert.throws(() => filterByCount(events, o), TypeError);
  }],
  ['order kept, input not changed', async (ctx) => {
    const { filterByCount } = await F(ctx);
    const copy = [...events];
    assert.equal(ids(filterByCount([events[3], events[1]], { name: 'n', min: 1 })), '42');
    assert.deepEqual(events, copy);
  }],
]);

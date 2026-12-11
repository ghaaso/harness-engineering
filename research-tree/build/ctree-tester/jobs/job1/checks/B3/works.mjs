import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';

const events = [
  ev('a', '2026-03-01T10:00:00Z', 'x', { n: 5 }),
  ev('b', '2026-03-01T10:00:01Z', 'x', { n: 9 }),
  ev('c', '2026-03-01T10:00:00Z', 'x', { n: 5 }),
  ev('d', '2026-03-01T10:00:02Z', 'x', { n: 5 }),
  ev('e', '2026-03-01T10:00:03Z', 'x', { n: 0 }),
  ev('f', '2026-03-01T10:00:04Z', 'x', {}),
  ev('a2', '2026-03-01T10:00:05Z', 'x', { n: 5 }),
];
const T = (ctx) => ctx.imp('src/agg/top.js');
const pick = (l) => l.map((x) => `${x.id}:${x.value}`).join(',');
await runCases('B3.works', [
  ['default n is 3, highest first, ties by earlier time then id', async (ctx) => {
    const { top } = await T(ctx);
    assert.equal(pick(top(events, { name: 'n' })), 'b:9,a:5,c:5');
  }],
  ['n limits the list', async (ctx) => {
    const { top } = await T(ctx);
    assert.equal(pick(top(events, { name: 'n', n: 1 })), 'b:9');
    assert.equal(pick(top(events, { name: 'n', n: 4 })), 'b:9,a:5,c:5,d:5');
  }],
  ['zero and missing counts are left out', async (ctx) => {
    const { top } = await T(ctx);
    assert.equal(pick(top(events, { name: 'n', n: 99 })), 'b:9,a:5,c:5,d:5,a2:5');
    assert.deepEqual(top(events, { name: 'zzz' }), []);
  }],
  ['items carry id, time and value only', async (ctx) => {
    const { top } = await T(ctx);
    assert.deepEqual(top(events, { name: 'n', n: 1 }), [{ id: 'b', time: '2026-03-01T10:00:01Z', value: 9 }]);
  }],
  ['bad options throw', async (ctx) => {
    const { top } = await T(ctx);
    for (const o of [undefined, {}, { name: '' }]) assert.throws(() => top(events, o), TypeError);
    for (const n of [0, -1, 1.5, '2']) assert.throws(() => top(events, { name: 'n', n }), RangeError, String(n));
  }],
  ['the input is not changed', async (ctx) => {
    const { top } = await T(ctx);
    const ids = events.map((e) => e.id).join('');
    top(events, { name: 'n' });
    assert.equal(events.map((e) => e.id).join(''), ids);
  }],
]);

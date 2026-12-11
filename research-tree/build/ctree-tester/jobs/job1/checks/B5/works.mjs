import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';

const V = (ctx) => ctx.imp('src/validate/order.js');
const at = (id, s, ln) => ev(id, `2026-03-01T10:00:${s}Z`, 'x', {}, ln);
await runCases('B5.works', [
  ['in order is fine, equal times are fine', async (ctx) => {
    const { checkOrder } = await V(ctx);
    assert.deepEqual(checkOrder([]), []);
    assert.deepEqual(checkOrder([at('a', '01', 1), at('b', '01', 2), at('c', '02', 3)]), []);
  }],
  ['an event earlier than the one before it is a problem', async (ctx) => {
    const { checkOrder } = await V(ctx);
    assert.deepEqual(checkOrder([at('a', '05', 1), at('b', '03', 2), at('c', '04', 3)]), [
      { code: 'out-of-order', id: 'b', line: 2 },
    ]);
  }],
  ['each step back is its own problem; the comparison is with the previous event', async (ctx) => {
    const { checkOrder } = await V(ctx);
    const r = checkOrder([at('a', '09', 1), at('b', '08', 4), at('c', '07', 5), at('d', '08', 6), at('e', '06', 9)]);
    assert.deepEqual(r, [
      { code: 'out-of-order', id: 'b', line: 4 },
      { code: 'out-of-order', id: 'c', line: 5 },
      { code: 'out-of-order', id: 'e', line: 9 },
    ]);
  }],
  ['milliseconds count', async (ctx) => {
    const { checkOrder } = await V(ctx);
    const r = checkOrder([ev('a', '2026-03-01T10:00:00.900Z', 'x', {}, 1), ev('b', '2026-03-01T10:00:00.100Z', 'x', {}, 2)]);
    assert.equal(r.length, 1);
  }],
]);

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { checkOrder } from '../src/validate/order.js';

const ev = (id, line, t) => ({ counts: {}, id, kind: 'x', line, t, time: '1970-01-01T00:00:00Z' });

test('finds an event that goes back in time', () => {
  assert.deepEqual(checkOrder([ev('a', 1, 5), ev('b', 2, 3)]), [{ code: 'out-of-order', id: 'b', line: 2 }]);
});

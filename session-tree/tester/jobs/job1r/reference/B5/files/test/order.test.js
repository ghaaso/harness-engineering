import assert from 'node:assert/strict';
import test from 'node:test';
import { checkOrder, isOrdered, longestRun, maxLateness, orderedRuns, sortEvents } from '../src/validate/order.js';

const ev = (id, t, line) => ({ counts: {}, id, kind: 'k', line, t, time: '2026-03-01T10:00:00Z' });
const E = [ev('a', 5, 1), ev('b', 9, 2), ev('c', 7, 3)];

test('order is checked', () => {
  assert.deepEqual(checkOrder(E), [{ code: 'out-of-order', id: 'c', line: 3 }]);
  assert.equal(isOrdered(E), false);
  assert.equal(maxLateness(E), 2);
});

test('runs and sorting', () => {
  assert.equal(longestRun(E), 2);
  assert.deepEqual(orderedRuns(E), [{ from: 1, to: 2 }, { from: 3, to: 3 }]);
  assert.deepEqual(sortEvents(E).map((e) => e.id), ['a', 'c', 'b']);
});

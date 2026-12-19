import assert from 'node:assert/strict';
import test from 'node:test';
import { histogram, rankOf, shares, topBy, topKinds } from '../src/agg/top.js';

const ev = (id, time, kind, counts = {}) => ({ counts, id, kind, line: 1, t: Date.parse(time), time });
const E = [ev('a', '2026-03-01T10:00:00Z', 'x', { n: 5 }), ev('b', '2026-03-01T10:00:01Z', 'y', { n: 9 }), ev('c', '2026-03-01T10:00:02Z', 'x')];

test('rankings', () => {
  assert.deepEqual(topBy(E, 'n'), [{ id: 'b', rank: 1, value: 9 }, { id: 'a', rank: 2, value: 5 }]);
  assert.deepEqual(topKinds(E, { limit: 1 }), [{ count: 2, kind: 'x' }]);
  assert.equal(rankOf(E, 'n', 'a'), 2);
});

test('shares and histogram', () => {
  assert.deepEqual(shares(E, 'n'), { x: 0.357, y: 0.643 });
  assert.deepEqual(histogram(E, 'n', 5).map((h) => h.from), [0, 5]);
  assert.throws(() => topBy(E, 'n', { limit: 0 }), RangeError);
});

import assert from 'node:assert/strict';
import test from 'node:test';
import { busiest, fillGaps, movingSum, peakWindow, perBucket } from '../src/agg/per-bucket.js';

const ev = (id, time, counts = {}) => ({ counts, id, kind: 'k', line: 1, t: Date.parse(time), time });

test('buckets per minute', () => {
  const b = perBucket([ev('a', '2026-03-01T10:00:10Z', { n: 2 }), ev('b', '2026-03-01T10:00:50Z', { n: 3 }), ev('c', '2026-03-01T10:02:00Z')], 'minute');
  assert.deepEqual(b, [{ count: 2, counts: { n: 5 }, key: '2026-03-01T10:00:00Z' }, { count: 1, counts: {}, key: '2026-03-01T10:02:00Z' }]);
  assert.equal(fillGaps(b, 'minute').length, 3);
  assert.equal(busiest(b), b[0]);
});

test('moving sums and the peak window', () => {
  const b = [{ count: 1, counts: {}, key: 'a' }, { count: 4, counts: {}, key: 'b' }, { count: 2, counts: {}, key: 'c' }];
  assert.deepEqual(movingSum(b, 2).map((x) => x.sum), [1, 5, 6]);
  assert.deepEqual(peakWindow(b, 2), { count: 6, from: 'b', to: 'c' });
  assert.throws(() => movingSum(b, 0), RangeError);
});

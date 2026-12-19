import assert from 'node:assert/strict';
import test from 'node:test';
import { ewma, peakRate, rateOf, ratesBy, trend } from '../src/agg/rate.js';

const ev = (id, time, counts = {}) => ({ counts, id, kind: 'k', line: 1, t: Date.parse(time), time });
const E = [ev('a', '2026-03-01T10:00:00Z', { n: 60 }), ev('b', '2026-03-01T10:00:30Z', { n: 60 }), ev('c', '2026-03-01T10:01:00Z', { n: 30 })];

test('rates', () => {
  assert.deepEqual(rateOf(E, 'n'), { rate: 2.5, spanMs: 60000, total: 150 });
  assert.deepEqual(ratesBy(E, 'n', 'minute').map((r) => r.rate), [2, 0.5]);
  assert.equal(peakRate(E, 'n', 'minute').key, '2026-03-01T10:00:00Z');
  assert.deepEqual(trend(E, 'n', 'minute'), [{ change: 'down', key: '2026-03-01T10:01:00Z' }]);
});

test('moving average', () => {
  assert.deepEqual(ewma(E, 'n', 'minute', 0.5).map((x) => x.value), [2, 1.25]);
  assert.throws(() => ewma(E, 'n', 'minute', 0), RangeError);
});

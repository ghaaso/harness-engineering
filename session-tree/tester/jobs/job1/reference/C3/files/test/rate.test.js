import { test } from 'node:test';
import assert from 'node:assert/strict';
import { rate } from '../src/agg/rate.js';

const ev = (id, time, counts) => ({ counts, id, kind: 'x', line: 1, t: Date.parse(time), time });

test('rate over the span', () => {
  const r = rate([ev('a', '2026-03-01T10:00:00Z', { n: 5 }), ev('b', '2026-03-01T10:00:10Z', { n: 15 })], { name: 'n' });
  assert.deepEqual(r, { name: 'n', perSecond: 2, spanMs: 10000, total: 20 });
});

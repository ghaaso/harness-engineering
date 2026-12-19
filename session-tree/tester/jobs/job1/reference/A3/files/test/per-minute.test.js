import { test } from 'node:test';
import assert from 'node:assert/strict';
import { perMinute } from '../src/agg/per-minute.js';

const ev = (id, time, counts) => ({ counts, id, kind: 'x', line: 1, t: Date.parse(time), time });

test('buckets by utc minute', () => {
  const r = perMinute([ev('a', '2026-03-01T10:00:05Z', { n: 1 }), ev('b', '2026-03-01T10:00:50Z', { n: 2 })]);
  assert.deepEqual(r, { '2026-03-01T10:00': { count: 2, counts: { n: 3 } } });
});

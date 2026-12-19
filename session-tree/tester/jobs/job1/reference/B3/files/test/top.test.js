import { test } from 'node:test';
import assert from 'node:assert/strict';
import { top } from '../src/agg/top.js';

const ev = (id, time, counts) => ({ counts, id, kind: 'x', line: 1, t: Date.parse(time), time });

test('top by a count', () => {
  const r = top([ev('a', '2026-03-01T10:00:00Z', { n: 1 }), ev('b', '2026-03-01T10:00:01Z', { n: 9 })], { name: 'n', n: 1 });
  assert.deepEqual(r, [{ id: 'b', time: '2026-03-01T10:00:01Z', value: 9 }]);
});

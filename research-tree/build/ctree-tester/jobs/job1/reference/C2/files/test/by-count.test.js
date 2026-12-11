import { test } from 'node:test';
import assert from 'node:assert/strict';
import { filterByCount } from '../src/filters/by-count.js';

const ev = (id, counts) => ({ counts, id, kind: 'x', line: 1, t: 0, time: '1970-01-01T00:00:00Z' });

test('min and max are inclusive', () => {
  const events = [ev('a', { n: 1 }), ev('b', { n: 5 }), ev('c', {})];
  assert.deepEqual(filterByCount(events, { name: 'n', min: 1, max: 5 }).map((e) => e.id), ['a', 'b']);
});

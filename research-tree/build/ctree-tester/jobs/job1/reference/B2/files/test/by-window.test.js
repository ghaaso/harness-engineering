import { test } from 'node:test';
import assert from 'node:assert/strict';
import { filterByWindow } from '../src/filters/by-window.js';

const ev = (id, time) => ({ counts: {}, id, kind: 'x', line: 1, t: Date.parse(time), time });

test('window is from inclusive, to exclusive', () => {
  const events = [ev('a', '2026-03-01T10:00:00Z'), ev('b', '2026-03-01T10:00:10Z')];
  assert.deepEqual(filterByWindow(events, { from: '2026-03-01T10:00:00Z', to: '2026-03-01T10:00:10Z' }).map((e) => e.id), ['a']);
});

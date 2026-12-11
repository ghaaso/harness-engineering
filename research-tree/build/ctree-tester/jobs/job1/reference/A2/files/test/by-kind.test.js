import { test } from 'node:test';
import assert from 'node:assert/strict';
import { filterByKind } from '../src/filters/by-kind.js';

const ev = (id, kind) => ({ counts: {}, id, kind, line: 1, t: 0, time: '1970-01-01T00:00:00Z' });

test('include and exclude', () => {
  const events = [ev('a', 'x'), ev('b', 'y'), ev('c', 'x')];
  assert.deepEqual(filterByKind(events, { include: ['x'] }).map((e) => e.id), ['a', 'c']);
  assert.deepEqual(filterByKind(events, { exclude: ['x'] }).map((e) => e.id), ['b']);
});

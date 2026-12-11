import assert from 'node:assert/strict';
import test from 'node:test';
import { checkDuplicates, dedupe, duplicateGroups, isUnique, uniqueEvents } from '../src/validate/duplicates.js';

const ev = (id, line) => ({ counts: {}, id, kind: 'k', line, t: 0, time: '2026-03-01T10:00:00Z' });
const E = [ev('a', 1), ev('b', 2), ev('a', 3)];

test('duplicates are found', () => {
  assert.deepEqual(checkDuplicates(E), [{ code: 'duplicate-id', id: 'a', line: 3 }]);
  assert.deepEqual(duplicateGroups(E), [{ count: 2, id: 'a', lines: [1, 3] }]);
  assert.equal(isUnique(E), false);
});

test('unique and dedupe', () => {
  assert.deepEqual(uniqueEvents(E).map((e) => e.line), [1, 2]);
  assert.deepEqual(dedupe(E, 'last').map((e) => e.line), [2, 3]);
  assert.throws(() => dedupe(E, 'x'), RangeError);
});

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { checkDuplicates } from '../src/validate/duplicates.js';

const ev = (id, line) => ({ counts: {}, id, kind: 'x', line, t: 0, time: '1970-01-01T00:00:00Z' });

test('finds a repeated id', () => {
  assert.deepEqual(checkDuplicates([ev('a', 1), ev('b', 2), ev('a', 3)]), [{ code: 'duplicate-id', id: 'a', line: 3 }]);
});

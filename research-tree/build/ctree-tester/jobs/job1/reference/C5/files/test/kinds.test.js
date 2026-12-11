import { test } from 'node:test';
import assert from 'node:assert/strict';
import { checkKinds } from '../src/validate/kinds.js';

const ev = (id, line, kind) => ({ counts: {}, id, kind, line, t: 0, time: '1970-01-01T00:00:00Z' });

test('finds a kind that is not allowed', () => {
  assert.deepEqual(checkKinds([ev('a', 1, 'x'), ev('b', 2, 'z')], ['x']), [{ code: 'unknown-kind', id: 'b', line: 2 }]);
});

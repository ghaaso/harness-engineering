import assert from 'node:assert/strict';
import test from 'node:test';
import { checkKinds, isKnown, KNOWN_KINDS, kindReport, suggest, unknownKinds } from '../src/validate/kinds.js';

const ev = (id, kind, line) => ({ counts: {}, id, kind, line, t: 0, time: '2026-03-01T10:00:00Z' });
const E = [ev('a', 'build', 1), ev('b', 'bulid', 2)];

test('unknown kinds are found', () => {
  assert.deepEqual(KNOWN_KINDS, ['build', 'deploy', 'request']);
  assert.deepEqual(checkKinds(E), [{ code: 'unknown-kind', id: 'b', line: 2 }]);
  assert.deepEqual(unknownKinds(E), ['bulid']);
  assert.equal(isKnown('deploy.x', ['deploy*']), true);
});

test('suggestions and the report', () => {
  assert.equal(suggest('dploy'), 'deploy');
  assert.equal(suggest('zzz'), null);
  assert.deepEqual(kindReport(E).unknown, 1);
});

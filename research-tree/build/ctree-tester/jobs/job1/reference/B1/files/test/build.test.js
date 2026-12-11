import { test } from 'node:test';
import assert from 'node:assert/strict';
import { describeBuild, readBuilds } from '../src/kinds/build.js';

test('reads build records', () => {
  const text = '{"id":"b1","time":"2026-03-01T10:00:00Z","kind":"build","counts":{"targets":4,"cached":1}}\n';
  const { records, errors } = readBuilds(text);
  assert.deepEqual(errors, []);
  assert.equal(records[0].built, 3);
  assert.equal(describeBuild(records[0]), 'b1: 3 built, 1 cached (25.0% hit)');
});

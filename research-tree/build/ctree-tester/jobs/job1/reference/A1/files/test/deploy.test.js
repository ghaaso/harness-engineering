import { test } from 'node:test';
import assert from 'node:assert/strict';
import { describeDeploy, readDeploys } from '../src/kinds/deploy.js';

test('reads deploy records', () => {
  const text = '{"id":"d1","time":"2026-03-01T10:00:00Z","kind":"deploy","counts":{"files":4,"failed":1}}\n';
  const { records, errors } = readDeploys(text);
  assert.deepEqual(errors, []);
  assert.equal(records[0].ok, 3);
  assert.equal(describeDeploy(records[0]), 'd1: 3/4 ok, 25.0% failed');
});

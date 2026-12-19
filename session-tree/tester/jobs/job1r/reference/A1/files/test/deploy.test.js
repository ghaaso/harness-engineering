import assert from 'node:assert/strict';
import test from 'node:test';
import { deployToLine, describeDeploy, readDeploys } from '../src/kinds/deploy.js';
import { readKind } from '../src/kinds/index.js';

test('reads one record', () => {
  const r = readDeploys('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"deploy","counts":{"files":4,"failed":1}}\n');
  assert.deepEqual(r.errors, []);
  assert.equal(r.records[0].ok, 3);
  assert.equal(describeDeploy(r.records[0]).startsWith('a: 3/4'), true);
});

test('round trip and registry', () => {
  const r = readDeploys('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"deploy","counts":{"files":4}}');
  assert.deepEqual(readDeploys(deployToLine(r.records[0])).records, r.records);
  assert.deepEqual(readKind('deploy', ''), { errors: [], records: [] });
});

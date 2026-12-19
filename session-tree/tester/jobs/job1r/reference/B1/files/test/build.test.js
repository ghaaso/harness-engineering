import assert from 'node:assert/strict';
import test from 'node:test';
import { buildToLine, describeBuild, readBuilds } from '../src/kinds/build.js';
import { readKind } from '../src/kinds/index.js';

test('reads one record', () => {
  const r = readBuilds('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"build","counts":{"targets":4,"cached":1}}\n');
  assert.deepEqual(r.errors, []);
  assert.equal(r.records[0].built, 3);
  assert.equal(describeBuild(r.records[0]).startsWith('a: 3/4'), true);
});

test('round trip and registry', () => {
  const r = readBuilds('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"build","counts":{"targets":4}}');
  assert.deepEqual(readBuilds(buildToLine(r.records[0])).records, r.records);
  assert.deepEqual(readKind('build', ''), { errors: [], records: [] });
});

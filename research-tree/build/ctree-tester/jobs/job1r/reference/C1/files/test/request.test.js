import assert from 'node:assert/strict';
import test from 'node:test';
import { requestToLine, describeRequest, readRequests } from '../src/kinds/request.js';
import { readKind } from '../src/kinds/index.js';

test('reads one record', () => {
  const r = readRequests('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"request","counts":{"calls":4,"errors":1}}\n');
  assert.deepEqual(r.errors, []);
  assert.equal(r.records[0].good, 3);
  assert.equal(describeRequest(r.records[0]).startsWith('a: 3/4'), true);
});

test('round trip and registry', () => {
  const r = readRequests('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"request","counts":{"calls":4}}');
  assert.deepEqual(readRequests(requestToLine(r.records[0])).records, r.records);
  assert.deepEqual(readKind('request', ''), { errors: [], records: [] });
});

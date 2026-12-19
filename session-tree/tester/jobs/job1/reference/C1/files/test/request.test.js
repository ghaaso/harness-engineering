import { test } from 'node:test';
import assert from 'node:assert/strict';
import { describeRequest, readRequests } from '../src/kinds/request.js';

test('reads request records', () => {
  const text = '{"id":"r1","time":"2026-03-01T10:00:00Z","kind":"request","counts":{"calls":8,"errors":2}}\n';
  const { records, errors } = readRequests(text);
  assert.deepEqual(errors, []);
  assert.equal(records[0].ok, 6);
  assert.equal(describeRequest(records[0]), 'r1: 6/8 ok, 25.0% errors');
});

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { parseLog } from '../src/parse.js';

test('parses a good line', () => {
  const { events, errors } = parseLog('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"n":2}}\n');
  assert.deepEqual(errors, []);
  assert.equal(events.length, 1);
  assert.equal(events[0].t, Date.parse('2026-03-01T10:00:00Z'));
  assert.deepEqual(events[0].counts, { n: 2 });
});

test('reports a bad line without throwing', () => {
  const { events, errors } = parseLog('oops\n');
  assert.equal(events.length, 0);
  assert.deepEqual(errors, [{ code: 'bad-json', line: 1 }]);
});

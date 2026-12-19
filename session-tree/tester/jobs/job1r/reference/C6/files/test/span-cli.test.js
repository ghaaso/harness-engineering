import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/span.js';

const LOG = '{"id":"a","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"n":60}}\n{"id":"b","time":"2026-03-01T10:01:00Z","kind":"x","counts":{"n":60}}\n';
const io = (out) => ({ err: () => {}, out: (s) => out.push(s), readText: () => LOG });

test('first, last and span', () => {
  const out = [];
  assert.equal(run(['f'], io(out)), 0);
  assert.equal(out.join(''), 'first: 2026-03-01T10:00:00Z\nlast: 2026-03-01T10:01:00Z\nspan: 1m\n');
});

test('rate and usage errors', () => {
  const out = [];
  assert.equal(run(['f', '--rate', 'n'], io(out)), 0);
  assert.match(out.join(''), /rate n: 2/);
  assert.equal(run(['f', '--unit', 'hour'], io([])), 2);
});

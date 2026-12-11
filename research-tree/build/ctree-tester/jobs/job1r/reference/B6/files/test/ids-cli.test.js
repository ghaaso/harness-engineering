import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/ids.js';

const LOG = '{"id":"a","time":"2026-03-01T10:00:01Z","kind":"x","counts":{"n":9}}\n{"id":"b","time":"2026-03-01T10:00:01Z","kind":"y","counts":{"n":4}}\n';
const io = (out) => ({ err: () => {}, out: (s) => out.push(s), readText: () => LOG });

test('lists ids in time order', () => {
  const out = [];
  assert.equal(run(['f'], io(out)), 0);
  assert.equal(out.join(''), 'a\t2026-03-01T10:00:01Z\tx\nb\t2026-03-01T10:00:01Z\ty\n');
});

test('top and usage errors', () => {
  const out = [];
  assert.equal(run(['f', '--top', '1', '--by', 'n'], io(out)), 0);
  assert.equal(out.join(''), '1\ta\t9\n');
  assert.equal(run(['f', '--top', '1'], io([])), 2);
});

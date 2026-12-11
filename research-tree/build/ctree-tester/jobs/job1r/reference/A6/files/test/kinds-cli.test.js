import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/kinds.js';

const LOG = '{"id":"a","time":"2026-03-01T10:00:00Z","kind":"x"}\n{"id":"b","time":"2026-03-01T10:00:01Z","kind":"y"}\n{"id":"c","time":"2026-03-01T10:00:02Z","kind":"x"}\n';
const io = (out, err) => ({ err: (s) => err.push(s), out: (s) => out.push(s), readText: () => LOG });

test('lists kinds', () => {
  const out = [];
  assert.equal(run(['f'], io(out, [])), 0);
  assert.equal(out.join(''), 'x\t2\ny\t1\n');
});

test('usage errors', () => {
  assert.equal(run(['f', '--busiest'], io([], [])), 2);
  assert.equal(run(['f', '--min', '0'], io([], [])), 2);
});

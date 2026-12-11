import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/errors.js';

const LOG = "{\"counts\":{\"n\":1},\"id\":\"a\",\"kind\":\"x\",\"time\":\"2026-03-01T10:00:00Z\"}\n{\"counts\":{},\"id\":\"\",\"kind\":\"x\",\"time\":\"2026-03-01T10:00:01Z\"}\n{\"counts\":{},\"id\":\"b\",\"kind\":\"x\",\"time\":\"yesterday\"}\n{\"counts\":{\"n\":-1},\"id\":\"c\",\"kind\":\"x\",\"time\":\"2026-03-01T10:00:02Z\"}\n{\"counts\":{},\"id\":\"\",\"kind\":\"x\",\"time\":\"nope\"}\n{\"counts\":{},\"id\":\"d\",\"kind\":\"x\",\"time\":\"nope\"}\n";
const io = (out, err) => ({ err: (s) => err.push(s), out: (s) => out.push(s), readText: () => LOG });

test('the command lists rows', () => {
  const out = [];
  assert.equal(run(['f', '--format', 'json'], io(out, [])), 0);
  assert.ok(Array.isArray(JSON.parse(out.join(''))));
});

test('usage errors', () => {
  assert.equal(run(['f', '--desc'], io([], [])), 2);
  assert.equal(run(['f', '--limit', '0'], io([], [])), 2);
});

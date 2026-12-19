import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/duplicates.js';

const LOG = "{\"counts\":{},\"id\":\"b\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:00Z\"}\n{\"counts\":{},\"id\":\"a\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:01Z\"}\n{\"counts\":{},\"id\":\"c\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:02Z\"}\n{\"counts\":{},\"id\":\"a\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:03Z\"}\n{\"counts\":{},\"id\":\"b\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:04Z\"}\n{\"counts\":{},\"id\":\"a\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:05Z\"}\n{\"counts\":{},\"id\":\"d\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:06Z\"}\n{\"counts\":{},\"id\":\"c\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:07Z\"}\n{\"counts\":{},\"id\":\"a\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:08Z\"}\n";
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

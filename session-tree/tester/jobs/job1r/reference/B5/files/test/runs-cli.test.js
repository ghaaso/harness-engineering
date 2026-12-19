import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/runs.js';

const LOG = "{\"counts\":{},\"id\":\"a\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:05Z\"}\n{\"counts\":{},\"id\":\"b\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:10Z\"}\n{\"counts\":{},\"id\":\"c\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:07Z\"}\n{\"counts\":{},\"id\":\"d\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:20Z\"}\n{\"counts\":{},\"id\":\"e\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:15Z\"}\n{\"counts\":{},\"id\":\"f\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:16Z\"}\n{\"counts\":{},\"id\":\"g\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:16Z\"}\n{\"counts\":{},\"id\":\"h\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:01Z\"}\n";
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

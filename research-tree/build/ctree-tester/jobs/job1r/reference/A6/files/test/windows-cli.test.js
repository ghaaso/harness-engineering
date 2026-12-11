import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/windows.js';

const LOG = "{\"counts\":{\"n\":2},\"id\":\"a\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:10Z\"}\n{\"counts\":{\"n\":3},\"id\":\"b\",\"kind\":\"k\",\"time\":\"2026-03-01T10:00:50Z\"}\n{\"counts\":{\"m\":4,\"n\":1},\"id\":\"c\",\"kind\":\"k\",\"time\":\"2026-03-01T10:01:05Z\"}\n{\"counts\":{\"n\":5},\"id\":\"d\",\"kind\":\"k\",\"time\":\"2026-03-01T10:03:30Z\"}\n{\"counts\":{\"n\":0},\"id\":\"e\",\"kind\":\"k\",\"time\":\"2026-03-01T10:03:40Z\"}\n{\"counts\":{\"n\":7},\"id\":\"f\",\"kind\":\"k\",\"time\":\"2026-03-01T10:04:00Z\"}\n";
const io = (out, err) => ({ err: (s) => err.push(s), out: (s) => out.push(s), readText: () => LOG });

test('the command lists rows', () => {
  const out = [];
  assert.equal(run(['f', "--size", "2", '--format', 'json'], io(out, [])), 0);
  assert.ok(Array.isArray(JSON.parse(out.join(''))));
});

test('usage errors', () => {
  assert.equal(run(['f', "--size", "2", '--desc'], io([], [])), 2);
  assert.equal(run(['f', "--size", "2", '--limit', '0'], io([], [])), 2);
});

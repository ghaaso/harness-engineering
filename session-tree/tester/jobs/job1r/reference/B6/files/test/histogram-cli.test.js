import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/histogram.js';

const LOG = "{\"counts\":{\"files\":12},\"id\":\"e1\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:00:00Z\"}\n{\"counts\":{\"targets\":8},\"id\":\"e2\",\"kind\":\"build\",\"time\":\"2026-03-01T10:00:30Z\"}\n{\"counts\":{\"files\":3},\"id\":\"e3\",\"kind\":\"request\",\"time\":\"2026-03-01T10:01:10Z\"}\n{\"counts\":{\"files\":12},\"id\":\"e4\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:02:00Z\"}\n{\"counts\":{\"files\":25},\"id\":\"e5\",\"kind\":\"build\",\"time\":\"2026-03-01T10:02:00Z\"}\n{\"counts\":{\"files\":2},\"id\":\"e6\",\"kind\":\"request\",\"time\":\"2026-03-01T10:04:00Z\"}\n{\"counts\":{\"files\":40},\"id\":\"e0\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:00:00Z\"}\n";
const io = (out, err) => ({ err: (s) => err.push(s), out: (s) => out.push(s), readText: () => LOG });

test('the command lists rows', () => {
  const out = [];
  assert.equal(run(['f', "--by", "files", "--width", "10", '--format', 'json'], io(out, [])), 0);
  assert.ok(Array.isArray(JSON.parse(out.join(''))));
});

test('usage errors', () => {
  assert.equal(run(['f', "--by", "files", "--width", "10", '--desc'], io([], [])), 2);
  assert.equal(run(['f', "--by", "files", "--width", "10", '--limit', '0'], io([], [])), 2);
});

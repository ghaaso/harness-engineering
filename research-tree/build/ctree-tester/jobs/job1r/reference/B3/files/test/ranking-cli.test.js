import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/ranking.js';

const LOG = "{\"counts\":{\"failed\":1,\"files\":12},\"id\":\"e1\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:00:00Z\"}\n{\"counts\":{\"cached\":5,\"targets\":8},\"id\":\"e2\",\"kind\":\"build\",\"time\":\"2026-03-01T10:00:30Z\"}\n{\"counts\":{\"calls\":40,\"errors\":2},\"id\":\"e3\",\"kind\":\"request\",\"time\":\"2026-03-01T10:01:10Z\"}\n{\"counts\":{\"files\":12},\"id\":\"e4\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:02:00Z\"}\n{\"counts\":{\"files\":12,\"targets\":3},\"id\":\"e5\",\"kind\":\"build\",\"time\":\"2026-03-01T10:02:00Z\"}\n{\"counts\":{\"calls\":1,\"files\":2},\"id\":\"e6\",\"kind\":\"request\",\"time\":\"2026-03-01T10:04:00Z\"}\n{\"counts\":{\"files\":12},\"id\":\"e0\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:00:00Z\"}\n";
const io = (out, err) => ({ err: (s) => err.push(s), out: (s) => out.push(s), readText: () => LOG });

test('the command lists rows', () => {
  const out = [];
  assert.equal(run(['f', "--by", "files", '--format', 'json'], io(out, [])), 0);
  assert.ok(Array.isArray(JSON.parse(out.join(''))));
});

test('usage errors', () => {
  assert.equal(run(['f', "--by", "files", '--desc'], io([], [])), 2);
  assert.equal(run(['f', "--by", "files", '--limit', '0'], io([], [])), 2);
});

import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/counts.js';

const LOG = "{\"counts\":{\"cached\":1,\"targets\":4},\"id\":\"a\",\"kind\":\"build\",\"time\":\"2026-03-01T10:00:00Z\"}\n{\"counts\":{\"failed\":1,\"files\":3},\"id\":\"b\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:00:01Z\"}\n{\"counts\":{\"targets\":2},\"id\":\"c\",\"kind\":\"build\",\"time\":\"2026-03-01T10:00:02Z\"}\n{\"counts\":{\"calls\":9,\"errors\":1},\"id\":\"d\",\"kind\":\"request\",\"time\":\"2026-03-01T10:00:03Z\"}\n{\"counts\":{\"files\":5,\"targets\":1},\"id\":\"e\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:00:04Z\"}\n";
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

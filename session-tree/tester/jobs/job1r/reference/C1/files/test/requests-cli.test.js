import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/requests.js';

const LOG = "{\"counts\":{\"calls\":8,\"errors\":2},\"id\":\"r3\",\"kind\":\"request\",\"time\":\"2026-03-01T10:02:00Z\"}\n{\"counts\":{\"calls\":4,\"errors\":1,\"retries\":3},\"id\":\"r1\",\"kind\":\"request\",\"time\":\"2026-03-01T10:00:00Z\"}\n{\"counts\":{\"calls\":10,\"errors\":5},\"id\":\"r2\",\"kind\":\"request\",\"time\":\"2026-03-01T10:01:00Z\"}\n{\"counts\":{\"calls\":5,\"errors\":0},\"id\":\"r4\",\"kind\":\"request\",\"time\":\"2026-03-01T10:03:00Z\"}\n{\"counts\":{\"calls\":2,\"errors\":1},\"id\":\"r5\",\"kind\":\"request\",\"time\":\"2026-03-01T10:03:00Z\"}\n{\"counts\":{\"x\":1},\"id\":\"z\",\"kind\":\"other\",\"time\":\"2026-03-01T10:04:00Z\"}\n";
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

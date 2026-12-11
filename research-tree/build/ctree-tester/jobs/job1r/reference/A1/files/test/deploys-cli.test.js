import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/deploys.js';

const LOG = "{\"counts\":{\"files\":8,\"failed\":2},\"id\":\"r3\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:02:00Z\"}\n{\"counts\":{\"files\":4,\"failed\":1,\"secs\":3},\"id\":\"r1\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:00:00Z\"}\n{\"counts\":{\"files\":10,\"failed\":5},\"id\":\"r2\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:01:00Z\"}\n{\"counts\":{\"files\":5,\"failed\":0},\"id\":\"r4\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:03:00Z\"}\n{\"counts\":{\"files\":2,\"failed\":1},\"id\":\"r5\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:03:00Z\"}\n{\"counts\":{\"x\":1},\"id\":\"z\",\"kind\":\"other\",\"time\":\"2026-03-01T10:04:00Z\"}\n";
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

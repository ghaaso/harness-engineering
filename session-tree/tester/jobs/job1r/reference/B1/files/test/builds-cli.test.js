import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/builds.js';

const LOG = "{\"counts\":{\"targets\":8,\"cached\":2},\"id\":\"r3\",\"kind\":\"build\",\"time\":\"2026-03-01T10:02:00Z\"}\n{\"counts\":{\"targets\":4,\"cached\":1,\"ms\":3},\"id\":\"r1\",\"kind\":\"build\",\"time\":\"2026-03-01T10:00:00Z\"}\n{\"counts\":{\"targets\":10,\"cached\":5},\"id\":\"r2\",\"kind\":\"build\",\"time\":\"2026-03-01T10:01:00Z\"}\n{\"counts\":{\"targets\":5,\"cached\":0},\"id\":\"r4\",\"kind\":\"build\",\"time\":\"2026-03-01T10:03:00Z\"}\n{\"counts\":{\"targets\":2,\"cached\":1},\"id\":\"r5\",\"kind\":\"build\",\"time\":\"2026-03-01T10:03:00Z\"}\n{\"counts\":{\"x\":1},\"id\":\"z\",\"kind\":\"other\",\"time\":\"2026-03-01T10:04:00Z\"}\n";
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

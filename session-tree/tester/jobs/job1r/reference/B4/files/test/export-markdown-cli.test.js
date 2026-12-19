import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/export-markdown.js';

const LOG = "{\"counts\":{\"cached\":1,\"targets\":2},\"id\":\"a\",\"kind\":\"build\",\"time\":\"2026-03-01T10:00:00Z\"}\n{\"counts\":{\"files\":3},\"id\":\"b,2\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:00:05Z\"}\n{\"counts\":{},\"id\":\"c\",\"kind\":\"say \\\"hi\\\"\",\"time\":\"2026-03-01T10:00:09.500Z\"}\n{\"counts\":{\"targets\":5},\"id\":\"d\",\"kind\":\"build\",\"time\":\"2026-03-01T10:00:10Z\"}\n{\"counts\":{\"failed\":1,\"files\":4},\"id\":\"e\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:00:11Z\"}\n";
const io = (out) => ({ err: () => {}, out: (s) => out.push(s), readText: () => LOG });

test('prints the summary form by default', () => {
  const out = [];
  assert.equal(run(['f'], io(out)), 0);
  assert.ok(out.join('').length > 0);
});

test('usage errors', () => {
  assert.equal(run(['f', '--what', 'x'], io([])), 2);
  assert.equal(run(['f', '--validators', 'x'], io([])), 2);
});

import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/kind-report.js';

const LOG = "{\"counts\":{},\"id\":\"e1\",\"kind\":\"build\",\"time\":\"2026-03-01T10:00:00Z\"}\n{\"counts\":{},\"id\":\"e2\",\"kind\":\"deploy\",\"time\":\"2026-03-01T10:00:01Z\"}\n{\"counts\":{},\"id\":\"e3\",\"kind\":\"deploy.canary\",\"time\":\"2026-03-01T10:00:02Z\"}\n{\"counts\":{},\"id\":\"e4\",\"kind\":\"bulid\",\"time\":\"2026-03-01T10:00:03Z\"}\n{\"counts\":{},\"id\":\"e5\",\"kind\":\"request\",\"time\":\"2026-03-01T10:00:04Z\"}\n{\"counts\":{},\"id\":\"e6\",\"kind\":\"Request\",\"time\":\"2026-03-01T10:00:05Z\"}\n{\"counts\":{},\"id\":\"e7\",\"kind\":\"build\",\"time\":\"2026-03-01T10:00:06Z\"}\n";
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

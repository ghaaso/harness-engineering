import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/smooth.js';

const LOG = "{\"counts\":{\"n\":60},\"id\":\"a\",\"kind\":\"x\",\"time\":\"2026-03-01T10:00:00Z\"}\n{\"counts\":{\"n\":60},\"id\":\"b\",\"kind\":\"x\",\"time\":\"2026-03-01T10:00:30Z\"}\n{\"counts\":{\"n\":30},\"id\":\"c\",\"kind\":\"x\",\"time\":\"2026-03-01T10:01:00Z\"}\n{\"counts\":{\"n\":60},\"id\":\"d\",\"kind\":\"x\",\"time\":\"2026-03-01T10:02:30Z\"}\n{\"counts\":{\"n\":120},\"id\":\"e\",\"kind\":\"x\",\"time\":\"2026-03-01T10:03:00Z\"}\n";
const io = (out, err) => ({ err: (s) => err.push(s), out: (s) => out.push(s), readText: () => LOG });

test('the command lists rows', () => {
  const out = [];
  assert.equal(run(['f', "--by", "n", "--alpha", "0.5", '--format', 'json'], io(out, [])), 0);
  assert.ok(Array.isArray(JSON.parse(out.join(''))));
});

test('usage errors', () => {
  assert.equal(run(['f', "--by", "n", "--alpha", "0.5", '--desc'], io([], [])), 2);
  assert.equal(run(['f', "--by", "n", "--alpha", "0.5", '--limit', '0'], io([], [])), 2);
});

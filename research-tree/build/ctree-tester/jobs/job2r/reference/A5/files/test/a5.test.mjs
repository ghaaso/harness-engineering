import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');
const { compile } = Mustache;

test('memo', () => {
  compile.clear();
  const f = compile('a{{x}}');
  assert.strictEqual(compile('a{{x}}'), f);
  assert.strictEqual(f({ x: '<' }), 'a&lt;');
  assert.strictEqual(compile.size(), 1);
});
test('config is part of the key', () => {
  compile.clear();
  const a = compile('<%x%>', ['<%', '%>']);
  assert.strictEqual(a({ x: 1 }), '1');
  assert.notStrictEqual(compile('<%x%>'), a);
  assert.strictEqual(compile('{{x}}', { mode: 'html', escape: (s) => s }).config.mode, 'html');
  assert.strictEqual(compile.size(), 2);
});
test('stats, limit, parse errors', () => {
  compile.clear();
  compile.stats(true);
  compile('a'); compile('a'); compile('b');
  assert.deepStrictEqual(compile.stats(), { hits: 1, misses: 2, evictions: 0, size: 2 });
  compile.setLimit(1);
  assert.strictEqual(compile.stats().evictions, 1);
  assert.throws(() => compile('{{#a}}'), (e) => e.code === 'UNCLOSED_SECTION');
  assert.throws(() => compile.setLimit(0), (e) => e.code === 'INVALID_OPTION');
  compile.setLimit(100);
});

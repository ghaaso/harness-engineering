import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');
const f = (tag, v) => Mustache.render('{{{ v | ' + tag + ' }}}', { v });

test('join and json', () => {
  assert.strictEqual(f('join -', ['a', 'b']), 'a-b');
  assert.strictEqual(f('json', { a: [1] }), '{"a":[1]}');
  assert.strictEqual(f('json 2', { a: 1 }), '{\n  "a": 1\n}');
});
test('lists', () => {
  assert.strictEqual(f('first', [3, 1]), '3');
  assert.strictEqual(f('last 2 | join', [1, 2, 3]), '2,3');
  assert.strictEqual(f('sort desc | join', [1, 3, 2]), '3,2,1');
  assert.strictEqual(f('sort by n | pick n | join', [{ n: 2 }, { n: 1 }]), '1,2');
  assert.strictEqual(f('uniq | length', [1, 1, 2]), '2');
});
test('objects and numbers', () => {
  assert.strictEqual(f('keys | join', { a: 1, b: 2 }), 'a,b');
  assert.strictEqual(f('get a.b', { a: { b: 'x' } }), 'x');
  assert.strictEqual(f('sum', [1, '2', 'x']), '3');
  assert.strictEqual(f('max', [1, 5, 2]), '5');
});

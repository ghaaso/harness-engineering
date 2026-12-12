import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');
const f = (tag, v) => Mustache.render('{{{ v | ' + tag + ' }}}', { v });

test('truncate and slug', () => {
  assert.strictEqual(f('truncate 5', 'Hello World'), 'Hell\u2026');
  assert.strictEqual(f('slug', 'Hello, World!'), 'hello-world');
});
test('padding', () => {
  assert.strictEqual(f('padstart 5 0', 7), '00007');
  assert.strictEqual(f('padend 4 "ab"', 'x'), 'xaba');
  assert.strictEqual(f('center 6 "*"', 'ab'), '**ab**');
  assert.strictEqual(f('center 5 "*"', 'ab'), '*ab**');
  assert.strictEqual(f('indent 2', 'a\n\nb'), '  a\n\n  b');
});
test('editing', () => {
  assert.strictEqual(f('replace "a b" _', 'xa by'), 'x_y');
  assert.strictEqual(f('wrap 10', 'the quick brown fox'), 'the quick\nbrown fox');
  assert.strictEqual(f('truncatewords 2', 'a  b c'), 'a b\u2026');
  assert.strictEqual(f('striptags', 'a <b>b</b>'), 'a b');
  assert.strictEqual(f('default "n/a"', ''), 'n/a');
  assert.strictEqual(f('reverse', 'ab\ud83d\ude00'), '\ud83d\ude00ba');
});

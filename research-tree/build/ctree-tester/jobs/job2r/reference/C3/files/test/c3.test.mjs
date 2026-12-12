import test from 'node:test';
import assert from 'node:assert';
import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');
const s = (v, shellOptions) => Mustache.render('{{v}}', { v }, undefined, { mode: 'shell', shellOptions });

test('single quotes', () => {
  assert.strictEqual(s("it's"), "'it'\\''s'");
  assert.strictEqual(s(''), "''");
  assert.strictEqual(Mustache.render('{{{v}}}', { v: "it's" }, undefined, { mode: 'shell' }), "it's");
});
test('styles and safe words', () => {
  assert.strictEqual(s('a"b$c', { style: 'double' }), '"a\\"b\\$c"');
  assert.strictEqual(s("a\n'b", { style: 'ansi' }), "$'a\\n\\'b'");
  assert.strictEqual(s('a/b-c', { safe: true }), 'a/b-c');
  assert.strictEqual(s('a b', { safe: true }), "'a b'");
  assert.throws(() => s('a\0b'), (e) => e.code === 'INVALID_VALUE');
});
test('words filter and exec', () => {
  const cmd = Mustache.render('printf %s {{{ v | shquote ansi }}}', { v: "x y'z\t" });
  assert.strictEqual(spawnSync('bash', ['-c', cmd], { encoding: 'utf8' }).stdout, "x y'z\t");
  assert.strictEqual(Mustache.render('{{{ v | shwords }}}', { v: ['a b', 'c'] }), "'a b' 'c'");
});

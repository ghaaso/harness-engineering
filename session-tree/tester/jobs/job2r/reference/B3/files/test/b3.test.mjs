import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');
const j = (v, jsonOptions) => Mustache.render('{{v}}', { v }, undefined, { mode: 'json', jsonOptions });

test('json mode round trip', () => {
  for (const v of ['plain', 'a"b', 'a\\b', 'line\nbreak', '\u0001']) assert.strictEqual(JSON.parse('"' + j(v) + '"'), v);
  assert.strictEqual(Mustache.render('{{{v}}}', { v: '"' }, undefined, { mode: 'json' }), '"');
});
test('options', () => {
  assert.strictEqual(j('café 😀', { ascii: true }), 'caf\\u00e9 \\ud83d\\ude00');
  assert.strictEqual(j('a/b', { slash: true }), 'a\\/b');
  assert.strictEqual(j('<a&b>', { html: true }), '\\u003ca\\u0026b\\u003e');
  assert.throws(() => j('x', { ascii: 1 }), (e) => e.code === 'INVALID_OPTION');
});
test('helpers', () => {
  assert.strictEqual(Mustache.json.unescape('a\\u0041'), 'aA');
  assert.strictEqual(Mustache.render('{{{ v | jsonquote slash }}}', { v: 'a/"' }), '"a\\/\\""');
});

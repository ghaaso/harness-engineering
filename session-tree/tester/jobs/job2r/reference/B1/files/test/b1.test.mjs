import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');
const render = (t, v = {}, c) => Mustache.render(t, v, undefined, c);

test('default tag', () => {
  assert.strictEqual(render('{{a ?? none}}', { a: '<b>' }), '&lt;b&gt;');
  assert.strictEqual(render('{{a ?? <none>}}'), '<none>');
});
test('chain, raw forms, filters', () => {
  assert.strictEqual(render('{{a ?? b ?? text}}', { b: 2 }), '2');
  assert.strictEqual(render('{{a ?? b ?? text}}'), 'text');
  assert.strictEqual(render('{{{a ?? x}}}', { a: '<i>' }), '<i>');
  assert.strictEqual(render('{{ a | trim ?? x }}', { a: '  ' }), 'x');
  assert.throws(() => render('{{ ?? x}}'), (e) => e.code === 'INVALID_TAG');
});
test('marker option', () => {
  assert.strictEqual(render('{{a ?: x}}', {}, { fallbackMarker: '?:' }), 'x');
  assert.throws(() => render('x', {}, { fallbackMarker: '?' }), (e) => e.code === 'INVALID_OPTION');
});

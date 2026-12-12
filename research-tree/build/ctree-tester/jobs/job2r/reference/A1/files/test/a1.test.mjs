import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');
const render = (t, v = {}, p, c) => Mustache.render(t, v, p, c);

test('block comments are removed', () => {
  assert.strictEqual(render('a{{!-- x }} y --}}b'), 'ab');
  assert.strictEqual(render('{{!-- open {{a}} tail', { a: 1 }), ' tail');
});
test('delimiters and partials', () => {
  assert.strictEqual(render('a<%!-- x --%>b', {}, undefined, { tags: ['<%', '%>'] }), 'ab');
  assert.strictEqual(render('{{>p}}', {}, { p: 'x{{!-- y --}}z' }), 'xz');
});
test('options', () => {
  assert.strictEqual(render('a\n  {{!-- x --}}  \nb', {}, undefined, { comments: { standalone: true } }), 'a\nb');
  assert.strictEqual(render('{{!-- a {{!-- b --}} c --}}d', {}, undefined, { comments: { nested: true } }), 'd');
  assert.throws(() => render('{{!-- x', {}, undefined, { comments: { strict: true } }), (e) => e.code === 'UNCLOSED_COMMENT');
});
test('blockComments lists them', () => {
  assert.deepStrictEqual(Mustache.blockComments('a\n{{!-- x --}}'), [{ text: ' x ', line: 2, start: 2, end: 14 }]);
});

import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');
const url = (tpl, v, urlOptions) => Mustache.render(tpl, v, undefined, { mode: 'url', urlOptions });

test('url mode', () => {
  assert.strictEqual(url('?q={{q}}', { q: 'a b&c' }), '?q=a%20b%26c');
  assert.strictEqual(url('{{{q}}}', { q: 'a b' }), 'a b');
});
test('options', () => {
  assert.strictEqual(url('{{q}}', { q: 'a b' }, { space: 'plus' }), 'a+b');
  assert.strictEqual(url('{{q}}', { q: 'a/b' }, { keep: '/' }), 'a/b');
  assert.strictEqual(url('{{q}}', { q: "it's" }, { strict: true }), 'it%27s');
  assert.throws(() => url('x', {}, { bogus: 1 }), (e) => e.code === 'INVALID_OPTION');
});
test('filters and api', () => {
  assert.strictEqual(Mustache.render('{{{ p | qs }}}', { p: { a: 1, b: ['x y', 'z'], c: null } }), 'a=1&b=x%20y&b=z');
  assert.strictEqual(Mustache.url.decode('a%20b+c', { space: 'plus' }), 'a b c');
  assert.strictEqual(Mustache.url.encode('\ud800'), '%EF%BF%BD');
});

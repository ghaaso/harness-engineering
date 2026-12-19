import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');
const { MustacheError } = createRequire(import.meta.url)('../lib/errors.js');

test('error shape', () => {
  const e = new MustacheError('SOME_CODE', 'boom');
  assert.strictEqual(e.message, 'mustache: boom');
  assert.strictEqual(e.code, 'SOME_CODE');
  assert.ok(e instanceof Error);
  assert.strictEqual(Mustache.MustacheError, MustacheError);
});
test('converted errors', () => {
  assert.throws(() => Mustache.render('{{ a | nope }}', { a: 1 }), (e) => e instanceof MustacheError && e.code === 'UNKNOWN_FILTER');
  assert.throws(() => Mustache.render('a', {}, {}, { mode: 'nope' }), (e) => e.code === 'UNKNOWN_MODE');
});

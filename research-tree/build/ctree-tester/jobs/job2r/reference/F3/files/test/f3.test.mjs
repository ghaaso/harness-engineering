import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');
const { MustacheError } = require('../lib/errors.js');

const catchIt = (fn) => { try { fn(); } catch (e) { return e; } return null; };

test('error shape', () => {
  const e = new MustacheError('SOME_CODE', 'boom', { line: 2, column: 3 });
  assert.strictEqual(e.message, 'mustache: boom');
  assert.strictEqual(e.code, 'SOME_CODE');
  assert.strictEqual(e.name, 'MustacheError');
  assert.ok(e instanceof Error);
  assert.strictEqual(Mustache.MustacheError, MustacheError);
  assert.deepStrictEqual(e.toJSON(), { name: 'MustacheError', code: 'SOME_CODE', message: 'mustache: boom', line: 2, column: 3 });
  assert.strictEqual(String(e), 'MustacheError [SOME_CODE]: mustache: boom');
  assert.ok(MustacheError.is(e));
  assert.strictEqual(new MustacheError('A', 'x', { cause: e }).cause, e);
  assert.strictEqual(catchIt(() => new MustacheError('bad code', 'x')).code, 'INVALID_ERROR_CODE');
});
test('converted errors', () => {
  assert.strictEqual(catchIt(() => Mustache.render('{{ a | nope }}', { a: 1 })).code, 'UNKNOWN_FILTER');
  assert.strictEqual(catchIt(() => Mustache.render('a', {}, {}, { mode: 'nope' })).code, 'UNKNOWN_MODE');
  assert.strictEqual(catchIt(() => Mustache.registry.defineFilter('x y', () => 1)).code, 'INVALID_NAME');
  assert.strictEqual(catchIt(() => Mustache.render('{{ a | trim "x }}', { a: 1 })).code, 'UNTERMINATED_QUOTE');
});
test('parse errors carry a position', () => {
  const e = catchIt(() => Mustache.render('ab\ncd {{x', {}));
  assert.strictEqual(e.code, 'UNCLOSED_TAG');
  assert.deepStrictEqual([e.line, e.column], [2, 7]);
  assert.strictEqual(catchIt(() => Mustache.parse('{{#a}}')).code, 'UNCLOSED_SECTION');
  assert.strictEqual(catchIt(() => Mustache.render(5, {})).code, 'INVALID_TEMPLATE');
});

import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');
const at = (required, view = {}, extra = {}) => { try { Mustache.render('x', view, undefined, { required, ...extra }); return 'ok'; } catch (e) { return [e.code, e.message, e.problems]; } };

test('required names', () => {
  assert.deepStrictEqual(at(['a', 'b'], { a: 1 }).slice(0, 2), ['MISSING_VARIABLE', 'mustache: missing required variable "b"']);
  assert.strictEqual(at(['a'], { a: null }), 'ok');
  assert.strictEqual(at('a')[0], 'INVALID_OPTION');
});
test('entries with types', () => {
  assert.deepStrictEqual(at([{ name: 'n', type: 'number' }], { n: '5' }).slice(0, 2), ['WRONG_TYPE', 'mustache: required variable "n" must be a number']);
  assert.strictEqual(at([{ name: 'n', type: 'number', optional: true }], {}), 'ok');
  assert.deepStrictEqual(at([{ oneOf: ['a', 'b'] }]).slice(0, 2), ['MISSING_ONE_OF', 'mustache: one of "a", "b" is required']);
});
test('all problems and the template', () => {
  assert.deepStrictEqual(at(['a', 'b'], {}, { requiredAll: true })[2], [{ code: 'MISSING_VARIABLE', name: 'a' }, { code: 'MISSING_VARIABLE', name: 'b' }]);
  assert.strictEqual(at([], { x: 1 }, { requiredFromTemplate: true }), 'ok');
  assert.deepStrictEqual(Mustache.variablesOf('{{a}}{{{b | trim}}}{{#c}}{{d}}{{/c}}{{a}}'), ['a', 'b']);
});

import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('required', () => {
  assert.throws(() => Mustache.render('x', { a: 1 }, undefined, { required: ['a', 'b'] }), (e) => e.code === 'MISSING_VARIABLE');
  assert.strictEqual(Mustache.render('x', { a: 0 }, undefined, { required: ['a'] }), 'x');
});

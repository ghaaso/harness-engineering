import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('strict mode', () => {
  assert.throws(() => Mustache.render('{{a}}', {}, undefined, { strict: true }), (e) => e.code === 'UNDEFINED_VARIABLE');
  assert.strictEqual(Mustache.render('{{a}}', {}), '');
});

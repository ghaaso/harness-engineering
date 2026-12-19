import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('default tag', () => {
  assert.strictEqual(Mustache.render('{{a ?? none}}|{{b ?? none}}', { a: 'x' }), 'x|none');
});

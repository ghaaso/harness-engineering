import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('block comment', () => {
  assert.strictEqual(Mustache.render('a{{!-- x }} y\nz --}}b', {}), 'ab');
});

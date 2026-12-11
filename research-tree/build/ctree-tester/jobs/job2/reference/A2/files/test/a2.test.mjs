import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('case filters', () => {
  assert.strictEqual(Mustache.render('{{ a | upper }} {{ a | lower }} {{ a | capitalize }}', { a: 'hELLo' }), 'HELLO hello Hello');
});

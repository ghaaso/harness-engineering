import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('url mode', () => {
  assert.strictEqual(Mustache.render('?q={{q}}', { q: 'a b&c' }, undefined, { mode: 'url' }), '?q=a%20b%26c');
});

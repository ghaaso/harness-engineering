import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('repeat tag', () => {
  assert.strictEqual(Mustache.render('{{#repeat 3}}{{a}}-{{/repeat}}', { a: 1 }), '1-1-1-');
});

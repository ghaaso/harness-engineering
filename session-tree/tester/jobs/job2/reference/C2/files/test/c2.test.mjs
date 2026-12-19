import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('data filters', () => {
  assert.strictEqual(Mustache.render('{{ a | join - }}|{{{ a | json }}}', { a: [1, 2] }), '1-2|[1,2]');
});

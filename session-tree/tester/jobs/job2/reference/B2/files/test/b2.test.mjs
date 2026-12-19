import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('text filters', () => {
  assert.strictEqual(Mustache.render('{{ a | truncate 5 }}|{{ a | slug }}', { a: 'Hello World' }), 'Hell…|hello-world');
});

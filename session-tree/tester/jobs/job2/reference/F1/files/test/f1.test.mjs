import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');

test('renders as before', () => {
  assert.strictEqual(Mustache.render('Hi {{n}}', { n: 'x' }), 'Hi x');
});
test('extensions list exists', () => {
  assert.ok(Array.isArray(Mustache.extensions));
});

import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('max depth', () => {
  const t = '{{#a}}{{#b}}x{{/b}}{{/a}}';
  assert.strictEqual(Mustache.render(t, { a: { b: true } }, undefined, { maxDepth: 2 }), 'x');
  assert.throws(() => Mustache.render(t, { a: { b: true } }, undefined, { maxDepth: 1 }), (e) => e.code === 'DEPTH_EXCEEDED');
});

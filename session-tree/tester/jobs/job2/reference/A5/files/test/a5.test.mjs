import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('compile memo', () => {
  const f = Mustache.compile('a{{x}}');
  assert.strictEqual(f, Mustache.compile('a{{x}}'));
  assert.strictEqual(f({ x: 1 }), 'a1');
});

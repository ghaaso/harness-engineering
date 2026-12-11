import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('cache limit', () => {
  Mustache.setCacheLimit(2);
  for (const t of ['a{{x}}', 'b{{x}}', 'c{{x}}']) Mustache.render(t, {});
  assert.strictEqual(Mustache.cacheSize(), 2);
  Mustache.setCacheLimit(Infinity);
});

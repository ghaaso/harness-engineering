import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('json mode', () => {
  assert.strictEqual(Mustache.render('"{{q}}"', { q: 'a"b\n' }, undefined, { mode: 'json' }), '"a\\"b\\n"');
});

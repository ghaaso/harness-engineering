import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('shell mode', () => {
  assert.strictEqual(Mustache.render('echo {{q}}', { q: "it's" }, undefined, { mode: 'shell' }), "echo 'it'\\''s'");
});

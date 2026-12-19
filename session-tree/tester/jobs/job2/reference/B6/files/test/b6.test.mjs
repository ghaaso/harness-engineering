import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('renderFile', () => {
  assert.throws(() => Mustache.renderFile('/no/such/file', {}), (e) => e.code === 'FILE_NOT_FOUND');
});

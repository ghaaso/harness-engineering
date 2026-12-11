import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('render memo', () => {
  Mustache.renderMemo.clear();
  Mustache.renderMemo('{{a}}', { a: 1 });
  assert.strictEqual(Mustache.renderMemo('{{a}}', { a: 1 }), '1');
  assert.strictEqual(Mustache.renderMemo.stats().hits, 1);
});

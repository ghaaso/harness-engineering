import test from 'node:test';
import assert from 'node:assert';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');

test('renders as before', () => {
  assert.strictEqual(Mustache.render('Hi {{n}}', { n: 'x' }), 'Hi x');
});
test('extensions list exists and is frozen', () => {
  assert.ok(Array.isArray(Mustache.extensions));
  assert.ok(Object.isFrozen(Mustache.extensions));
});
test('directory and lookup helpers', () => {
  assert.ok(path.isAbsolute(Mustache.extensionsDir));
  assert.strictEqual(Mustache.hasExtension('no-such-extension'), false);
});
test('esm entry', async () => {
  const esm = await import('../lib/index.mjs');
  assert.strictEqual(esm.default, Mustache);
  assert.strictEqual(esm.render('{{a}}', { a: 1 }), '1');
});
test('package.json', () => {
  const p = JSON.parse(fs.readFileSync(new URL('../package.json', import.meta.url), 'utf8'));
  assert.strictEqual(p.scripts.test, 'node --test');
  assert.strictEqual(p.exports['./esm'], './lib/index.mjs');
  assert.ok(os.tmpdir());
});

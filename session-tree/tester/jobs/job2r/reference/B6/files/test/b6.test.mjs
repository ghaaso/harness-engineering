import test from 'node:test';
import assert from 'node:assert';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'b6-'));
const T = path.join(dir, 't.mustache');
fs.writeFileSync(T, '\ufeffHi {{n}}{{>p}}\r\n');
fs.writeFileSync(path.join(dir, 'p.mustache'), '!');
fs.mkdirSync(path.join(dir, 'sub'));
fs.writeFileSync(path.join(dir, 'sub', 'q.mustache'), 'Q');
const caught = (fn) => { try { fn(); } catch (e) { return e; } return null; };

test('render with a partials directory', () => {
  assert.strictEqual(Mustache.renderFile(T, { n: 1 }, { partialsDir: dir }), 'Hi 1!\r\n');
  assert.strictEqual(Mustache.renderFile(T, { n: 1 }, { partialsDir: dir, eol: 'lf', partials: { p: '?' } }), 'Hi 1?\n');
});
test('nested names and options', () => {
  fs.writeFileSync(T, '{{>sub/q}}');
  assert.strictEqual(Mustache.renderFile(T, {}, { partialsDir: dir }), '');
  assert.strictEqual(Mustache.renderFile(T, {}, { partialsDir: dir, partialsNested: true }), 'Q');
  assert.strictEqual(caught(() => Mustache.renderFile(T, {}, { encoding: 'utf16' })).code, 'INVALID_OPTION');
  assert.strictEqual(caught(() => Mustache.renderFile(dir, {})).code, 'NOT_A_FILE');
  assert.strictEqual(caught(() => Mustache.renderFile(T, {}, { maxBytes: 3 })).code, 'FILE_TOO_LARGE');
});
test('cache and async', async () => {
  Mustache.renderFile.clear();
  Mustache.renderFile(T, {}, { cache: true, partialsDir: dir, partialsNested: true });
  Mustache.renderFile(T, {}, { cache: true, partialsDir: dir, partialsNested: true });
  assert.deepStrictEqual(Mustache.renderFile.stats(), { reads: 2, hits: 2, size: 2 });
  assert.strictEqual(await Mustache.renderFileAsync(T, {}, { partialsDir: dir, partialsNested: true }), 'Q');
  await assert.rejects(() => Mustache.renderFileAsync(path.join(dir, 'none'), {}), (e) => e.code === 'FILE_NOT_FOUND');
});

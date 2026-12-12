import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');
const m = Mustache.renderMemo;

test('memo and stats', () => {
  m.clear();
  assert.strictEqual(m('{{a}}', { a: 1 }), '1');
  assert.strictEqual(m('{{a}}', { a: 1 }), '1');
  assert.deepStrictEqual(m.stats(), { hits: 1, misses: 1, size: 1 });
});
test('limit, keys and entries', () => {
  m.clear();
  m.setLimit(2);
  m('a'); m('b'); m('c');
  assert.deepStrictEqual(m.info(), { limit: 2, ttl: Infinity, evictions: 1, expired: 0 });
  assert.ok(!m.has('a') && m.has('b') && m.drop('b') && !m.drop('b'));
  assert.strictEqual(m.keyOf('x', { f() {} }), null);
  assert.strictEqual(m.entries().length, 1);
  assert.throws(() => m.setLimit(0), (e) => e.code === 'INVALID_OPTION');
  m.setLimit(200);
});
test('time to live', () => {
  m.clear();
  let now = 1000;
  m.setClock(() => now);
  m.setTtl(50);
  m('a');
  now = 1049;
  m('a');
  now = 1050;
  m('a');
  assert.deepStrictEqual([m.stats().hits, m.stats().misses, m.info().expired], [1, 2, 1]);
  m.setTtl(Infinity);
  m.setClock();
});

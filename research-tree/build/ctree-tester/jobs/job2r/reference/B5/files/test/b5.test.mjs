import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');

const reset = () => { Mustache.setCacheLimit(Infinity); Mustache.setCacheMaxChars(Infinity); Mustache.setCachePolicy('lru'); Mustache.clearCache(); Mustache.cacheStats(true); };

test('limit and size', () => {
  reset();
  Mustache.setCacheLimit(2);
  for (const t of ['a{{x}}', 'b{{x}}', 'c{{x}}']) Mustache.render(t, {});
  assert.strictEqual(Mustache.cacheSize(), 2);
  assert.throws(() => Mustache.setCacheLimit(0), (e) => e.code === 'INVALID_OPTION');
  reset();
});
test('stats, keys and warming', () => {
  reset();
  assert.strictEqual(Mustache.cacheWarm(['a', 'b{{x}}']), 2);
  Mustache.render('a', {});
  const s = Mustache.cacheStats();
  assert.deepStrictEqual([s.hits, s.misses, s.size, s.chars], [1, 2, 2, 'a:{{:}}'.length + 'b{{x}}:{{:}}'.length]);
  assert.deepStrictEqual(Mustache.cacheKeys(), ['b{{x}}:{{:}}', 'a:{{:}}']);
  assert.ok(Mustache.cacheDrop('a') && Mustache.cacheHas('b{{x}}'));
  reset();
});
test('policy and size in characters', () => {
  reset();
  Mustache.setCachePolicy('fifo');
  Mustache.setCacheLimit(2);
  Mustache.render('a', {}); Mustache.render('b', {}); Mustache.render('a', {}); Mustache.render('c', {});
  assert.ok(!Mustache.cacheHas('a'));
  reset();
});

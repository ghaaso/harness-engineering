import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const reset = () => { M.setCacheLimit(Infinity); M.setCacheMaxChars(Infinity); M.setCachePolicy('lru'); M.clearCache(); M.cacheStats(true); };
      reset();
      for (const bad of ['lfu', undefined, 5, null, 'LRU']) {
        t.thrown('invalid policy ' + String(bad), () => M.setCachePolicy(bad), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: cache policy must be "lru" or "fifo"');
      }
      t.eq('policy kept after a failed set', M.cacheStats().policy, 'lru');
      M.setCachePolicy('fifo');
      t.eq('fifo is reported', M.cacheStats().policy, 'fifo');
      M.setCacheLimit(2);
      M.render('a', {}); M.render('b', {}); M.render('a', {}); M.render('c', {});
      t.eq('fifo: reading does not refresh', [M.cacheHas('a'), M.cacheHas('b'), M.cacheHas('c')], [false, true, true]);
      reset();
      M.setCacheMaxChars(30);
      M.render('a', {}); M.render('bb', {}); M.render('cc', {});
      t.eq('three keys fit in 30 characters', [M.cacheStats().chars, M.cacheKeys().length], [7 + 8 + 8, 3]);
      M.render('dd', {});
      t.eq('a fourth key does not: the oldest goes', [M.cacheHas('a'), M.cacheHas('dd'), M.cacheStats().chars, M.cacheStats().evictions], [false, true, 24, 1]);
      M.setCacheMaxChars(16);
      t.eq('lowering the size drops at once', [M.cacheKeys().length, M.cacheStats().chars, M.cacheStats().evictions], [2, 16, 2]);
      reset();
      M.setCacheMaxChars(10);
      t.is('a key longer than the size still renders', () => M.render('a long template {{x}}', { x: 1 }), 'a long template 1');
      t.eq('and is not stored, and is no eviction', [M.cacheStats().size, M.cacheStats().evictions, M.cacheStats().chars], [0, 0, 0]);
      reset();
      M.setCacheLimit(2);
      M.setCacheMaxChars(16);
      M.render('a', {}); M.render('bb', {}); M.render('cc', {});
      t.eq('both bounds hold', [M.cacheHas('a'), M.cacheHas('bb'), M.cacheHas('cc')], [false, true, true]);
      for (const bad of [0, -1, 1.5, '5', NaN, null, undefined]) {
        t.thrown('invalid size ' + String(bad), () => M.setCacheMaxChars(bad), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: cache size must be a whole number of at least 1 or Infinity');
      }
      t.eq('size kept after a failed set', M.cacheStats().maxChars, 16);
      reset();
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const reset = () => { M.setCacheLimit(Infinity); M.setCacheMaxChars(Infinity); M.setCachePolicy('lru'); M.clearCache(); M.cacheStats(true); };
      reset();
      t.eq('empty', M.cacheStats(), { hits: 0, misses: 0, evictions: 0, size: 0, chars: 0, limit: Infinity, maxChars: Infinity, policy: 'lru' });
      M.render('a{{x}}', {});
      M.render('a{{x}}', {});
      t.eq('a miss then a hit', M.cacheStats(), { hits: 1, misses: 1, evictions: 0, size: 1, chars: 12, limit: Infinity, maxChars: Infinity, policy: 'lru' });
      t.eq('the keys are the library\'s own', M.cacheKeys(), ['a{{x}}:{{:}}']);
      M.render('<%x%>', {}, undefined, ['<%', '%>']);
      t.eq('keys with other tags, oldest first', M.cacheKeys(), ['a{{x}}:{{:}}', '<%x%>:<%:%>']);
      const before = M.cacheStats();
      t.ok('has', M.cacheHas('a{{x}}') && M.cacheHas('<%x%>', ['<%', '%>']) && !M.cacheHas('a{{x}}', ['<%', '%>']) && !M.cacheHas('zzz'));
      t.eq('has is not a use', M.cacheStats(), before);
      t.eq('partials are cached too', (M.render('{{>p}}', {}, { p: 'zz' }), M.cacheKeys().slice(2)), ['{{>p}}:{{:}}', 'zz:{{:}}']);
      t.eq('stats(true) gives the counts and resets them', [M.cacheStats(true).misses, M.cacheStats().misses, M.cacheStats().size], [4, 0, 4]);
      t.ok('drop', M.cacheDrop('zz') === true && M.cacheDrop('zz') === false);
      t.eq('drop takes the key from the characters, no eviction', [M.cacheStats().chars === M.cacheKeys().reduce((n, k) => n + k.length, 0), M.cacheStats().evictions, M.cacheStats().size], [true, 0, 3]);
      M.setCacheLimit(1);
      t.eq('lowering the limit is counted as evictions', [M.cacheStats().evictions, M.cacheStats().size, M.cacheStats().limit], [2, 1, 1]);
      M.clearCache();
      t.eq('clear empties but keeps the counts', [M.cacheStats().size, M.cacheStats().chars, M.cacheStats().evictions], [0, 0, 2]);
      reset();
      t.eq('warm', M.cacheWarm(['p', 'q', 'p']), 2);
      t.eq('warm: all cached', M.cacheWarm(['p', 'q']), 0);
      t.eq('warm with tags', M.cacheWarm(['p'], ['<%', '%>']), 1);
      t.eq('warm cached them', [M.cacheHas('q'), M.cacheHas('p', ['<%', '%>'])], [true, true]);
      t.eq('warm counts like parses', [M.cacheStats().misses, M.cacheStats().hits], [3, 3]);
      for (const bad of ['p', null, [1], undefined, { length: 1 }]) {
        t.thrown('warm needs strings in an array: ' + JSON.stringify(bad), () => M.cacheWarm(bad), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: cacheWarm needs an array of templates');
      }
      t.thrown('warm parses for real', () => M.cacheWarm(['{{#a}}']), (e) => e.code === 'UNCLOSED_SECTION');
      reset();
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

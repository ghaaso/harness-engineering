import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const k = M.compile;
      const wipe = () => { for (const e of k.keys()) k.drop(e.template, e.config); };
      k.setLimit(100);
      wipe();
      k.stats(true);
      k('a'); k('a'); k('b');
      t.eq('counts', k.stats(), { hits: 1, misses: 2, evictions: 0, size: 2 });
      t.eq('reset gives the counts first', k.stats(true), { hits: 1, misses: 2, evictions: 0, size: 2 });
      t.eq('then zero', k.stats(), { hits: 0, misses: 0, evictions: 0, size: 2 });
      t.eq('limit', k.limit(), 100);
      k.setLimit(2);
      k('c');
      t.eq('oldest dropped', k.keys().map((e) => e.template), ['b', 'c']);
      t.eq('one eviction', k.stats().evictions, 1);
      t.ok('has', k.has('b') && !k.has('a'));
      k('d');
      t.ok('has does not count as a use', !k.has('b') && k.has('c') && k.has('d'));
      k.setLimit(1);
      t.eq('lowering drops at once', [k.size(), k.stats().evictions], [1, 3]);
      t.eq('limit after lowering', k.limit(), 1);
      t.ok('drop', k.drop('d') === true && k.drop('d') === false && k.size() === 0);
      t.eq('a drop is no eviction', k.stats().evictions, 3);
      k.setLimit(Infinity);
      t.eq('infinite limit', k.limit(), Infinity);
      for (const bad of [0, -1, 1.5, '3', NaN, null, undefined]) {
        t.thrown('invalid limit ' + String(bad), () => k.setLimit(bad), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: compile limit must be a whole number of at least 1 or Infinity');
      }
      t.eq('limit kept after a failed set', k.limit(), Infinity);
      t.thrown('not a string', () => k(5), (e) => e.code === 'INVALID_TEMPLATE' && e.message === 'mustache: invalid template: expected a string, got number');
      t.thrown('an array', () => k(['x']), (e) => e.message === 'mustache: invalid template: expected a string, got array');
      k.setLimit(100);
      wipe();
      const fns = k.warm(['w1', ['w2', ['<%', '%>']], 'w1']);
      t.ok('warm returns the functions in order', fns.length === 3 && fns[0] === fns[2] && fns[0].template === 'w1' && fns[1].template === 'w2' && Array.isArray(fns[1].config));
      t.ok('and they are kept', k.has('w1') && k.has('w2', ['<%', '%>']));
      t.thrown('warm: not an array', () => k.warm('w'), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: compile.warm needs an array of templates');
      t.thrown('warm: a template that does not parse', () => k.warm(['{{#a}}']), (e) => e.code === 'UNCLOSED_SECTION');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

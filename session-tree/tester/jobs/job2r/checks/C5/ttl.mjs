import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const m = M.renderMemo;
      m.clear(); m.setLimit(200); m.setTtl(Infinity); m.setClock();
      let now = 1000;
      m.setClock(() => now);
      m.setTtl(50);
      t.eq('ttl is reported', m.info().ttl, 50);
      m('a');
      now = 1049;
      t.ok('still fresh at 49', m.has('a'));
      m('a');
      t.eq('a hit', [m.stats().hits, m.stats().misses], [1, 1]);
      now = 1050;
      t.ok('stale at 50: has says no', !m.has('a'));
      m('a');
      t.eq('a stale entry is a miss and is replaced', [m.stats().hits, m.stats().misses, m.info().expired, m.stats().size], [1, 2, 1, 1]);
      now = 1099;
      t.eq('the new entry is fresh 49 later', (m('a'), m.stats().hits), 2);
      now = 1100;
      m('b');
      t.eq('entries and their age', m.entries().map((e) => e.age), [50, 0]);
      m.setTtl(Infinity);
      now = 99999;
      t.ok('without a ttl entries never go stale', m.has('b'));
      t.is('and hit', () => m('b'), 'b');
      m.setTtl(10);
      t.ok('a shorter ttl applies to old entries', !m.has('b'));
      for (const bad of [0, -5, 1.5, '10', NaN, null, undefined]) {
        t.thrown('invalid ttl ' + String(bad), () => m.setTtl(bad), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: memo ttl must be a whole number of at least 1 or Infinity');
      }
      t.eq('the ttl stays after a failed set', m.info().ttl, 10);
      t.thrown('a clock that is not a function', () => m.setClock(5), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: memo clock must be a function');
      t.thrown('null is not a clock', () => m.setClock(null), (e) => e.code === 'INVALID_OPTION');
      m.setClock();
      m.clear();
      m.setTtl(Infinity);
      m('real');
      t.ok('the real clock is back', m.entries()[0].age >= 0 && m.entries()[0].age < 1000);
      m.clear();
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

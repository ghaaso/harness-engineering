import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const m = M.renderMemo;
      const fresh = () => { m.clear(); m.setLimit(200); m.setTtl(Infinity); m.setClock(); };
      fresh();
      t.eq('the defaults', m.info(), { limit: 200, ttl: Infinity, evictions: 0, expired: 0 });
      m.setLimit(2);
      m('a'); m('b'); m('c');
      t.eq('the oldest was dropped', [m.has('a'), m.has('b'), m.has('c')], [false, true, true]);
      t.eq('counted', [m.info().evictions, m.stats().size, m.info().limit], [1, 2, 2]);
      m('b');
      m('d');
      t.eq('a hit does not renew an entry: the oldest still goes first', [m.has('b'), m.has('c'), m.has('d')], [false, true, true]);
      m.setLimit(1);
      t.eq('lowering the limit drops at once', [m.stats().size, m.info().evictions, m.has('d')], [1, 3, true]);
      m.setLimit(Infinity);
      t.eq('no limit', m.info().limit, Infinity);
      for (const bad of [0, -1, 1.5, '3', NaN, null, undefined]) {
        t.thrown('invalid limit ' + String(bad), () => m.setLimit(bad), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: memo limit must be a whole number of at least 1 or Infinity');
      }
      t.eq('the limit stays after a failed set', m.info().limit, Infinity);
      fresh();
      t.eq('keyOf is a string of the JSON of the arguments', JSON.parse(m.keyOf('{{a}}', { a: 1 }))[1], { a: 1 });
      m('{{a}}', { a: 1 });
      t.ok('has', m.has('{{a}}', { a: 1 }) && !m.has('{{a}}', { a: 2 }));
      t.eq('has is no use', m.stats(), { hits: 0, misses: 1, size: 1 });
      t.ok('drop', m.drop('{{a}}', { a: 1 }) === true && m.drop('{{a}}', { a: 1 }) === false);
      t.eq('a drop is no eviction', [m.stats().size, m.info().evictions], [0, 0]);
      m('{{a}}', { a: 1 });
      t.is('after a drop the call renders again', () => m('{{a}}', { a: 1 }), '1');
      t.eq('and counts', [m.stats().hits, m.stats().misses], [1, 2]);
      t.thrown('a render that throws', () => m('{{a | nope}}', { a: 1 }), (e) => e.code === 'UNKNOWN_FILTER');
      t.thrown('is not remembered, again', () => m('{{a | nope}}', { a: 1 }), (e) => e.code === 'UNKNOWN_FILTER');
      t.eq('counted as misses, nothing stored', [m.stats().misses, m.stats().size], [4, 1]);
      fresh();
      m('x'); m('y');
      t.eq('entries, oldest first', m.entries().map((e) => JSON.parse(e.key)[0]), ['x', 'y']);
      t.eq('clear resets all the counts', (m.setLimit(1), m('z'), m.clear(), [m.stats(), m.info().evictions]), [{ hits: 0, misses: 0, size: 0 }, 0]);
      t.eq('and keeps the settings', m.info().limit, 1);
      fresh();
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

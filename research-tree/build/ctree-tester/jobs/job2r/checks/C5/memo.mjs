import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const m = M.renderMemo;
      m.clear();
      t.is('first', () => m('{{a}}', { a: 1 }), '1');
      t.is('second', () => m('{{a}}', { a: 1 }), '1');
      t.eq('stats', m.stats(), { hits: 1, misses: 1, size: 1 });
      t.is('other view', () => m('{{a}}', { a: 2 }), '2');
      t.eq('stats after other view', m.stats(), { hits: 1, misses: 2, size: 2 });
      m.clear();
      t.is('mode a', () => m('{{a}}', { a: 'a b' }, undefined, { mode: 'html' }), 'a b');
      t.is('mode b', () => m('{{a}}', { a: 'a<b' }, undefined, { mode: 'html' }), 'a&lt;b');
      t.is('config is part of the key', () => m('{{a}}', { a: 'a b' }, undefined, { tags: ['<%', '%>'] }), '{{a}}');
      t.eq('three misses', m.stats().misses, 3);
      m.clear();
      t.eq('clear resets', m.stats(), { hits: 0, misses: 0, size: 0 });
      for (let i = 0; i < 201; i++) m('t{{a}}' + i, {});
      t.eq('bounded', m.stats().size, 200);
      m.clear();
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

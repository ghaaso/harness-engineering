import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const url = (tpl, v) => M.render(tpl, v, undefined, { mode: 'url' });
      t.is('query', () => url('?q={{q}}&n={{n}}', { q: 'a b&c/\u00e9', n: 5 }), '?q=a%20b%26c%2F%C3%A9&n=5');
      t.is('reserved', () => url('{{q}}', { q: '?=#:' }), '%3F%3D%23%3A');
      t.is('safe stays', () => url('{{q}}', { q: 'abc-_.~' }), 'abc-_.~');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

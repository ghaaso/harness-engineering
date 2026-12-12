import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.is('triple raw', () => M.render('{{{q}}}', { q: 'a b&c' }, undefined, { mode: 'url' }), 'a b&c');
      t.is('default html', () => M.render('{{q}}', { q: 'a b&c' }), 'a b&amp;c');
      t.is('html mode', () => M.render('{{q}}', { q: '<' }, undefined, { mode: 'html' }), '&lt;');
      t.is('with tags', () => M.render('<%q%>', { q: 'a b' }, undefined, { mode: 'url', tags: ['<%', '%>'] }), 'a%20b');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

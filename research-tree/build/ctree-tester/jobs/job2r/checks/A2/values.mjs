import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.is('number', () => M.render('{{ n | upper }}', { n: 12 }), '12');
      t.is('missing', () => M.render('[{{ n | upper }}]', {}), '[]');
      t.is('null', () => M.render('[{{ n | lower }}]', { n: null }), '[]');
      t.is('chain', () => M.render('{{ s | trim | upper }}', { s: ' ab ' }), 'AB');
      t.is('escaped after', () => M.render('{{ s | upper }}', { s: '<a>' }), '&lt;A&gt;');
      t.is('raw', () => M.render('{{{ s | upper }}}', { s: '<a>' }), '<A>');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

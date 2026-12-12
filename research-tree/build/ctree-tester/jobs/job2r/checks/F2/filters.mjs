import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      M.registry.filters.exclaim = (v, a, b) => String(v) + (a || '') + (b || '') + '!';
      t.is('trim', () => M.render('[{{ n | trim }}]', { n: '  x ' }), '[x]');
      t.is('args', () => M.render('{{ n | exclaim A B }}', { n: 'v' }), 'vAB!');
      t.is('chain', () => M.render('{{ n | trim | exclaim }}', { n: ' v ' }), 'v!');
      t.is('triple', () => M.render('{{{ n | exclaim }}}', { n: '<' }), '<!');
      t.is('escaped', () => M.render('{{ n | exclaim }}', { n: '<' }), '&lt;!');
      t.is('null skips', () => M.render('[{{ n | exclaim }}]', {}), '[]');
      t.is('section', () => M.render('{{#n | exclaim}}yes{{/n | exclaim}}', { n: 'v' }), 'yes');
      t.is('dotted', () => M.render('{{ a.b | trim }}', { a: { b: ' z ' } }), 'z');
      t.thrown('unknown filter', () => M.render('{{ n | nope }}', { n: 1 }), (e) => /^mustache: unknown filter "nope"$/.test(e.message));
      delete M.registry.filters.exclaim;
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

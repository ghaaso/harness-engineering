import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.is('string', () => M.render('{{a ?? none}}', { a: 'x' }), 'x');
      t.is('escaped', () => M.render('{{a ?? none}}', { a: '<b>' }), '&lt;b&gt;');
      t.is('number', () => M.render('{{a ?? none}}', { a: 5 }), '5');
      t.is('spaces and slash', () => M.render('{{ a ?? n/a }} and {{ b ?? two words }}', { a: '1' }), '1 and two words');
      t.is('dotted', () => M.render('{{u.name ?? anon}}', { u: { name: 'Z' } }), 'Z');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

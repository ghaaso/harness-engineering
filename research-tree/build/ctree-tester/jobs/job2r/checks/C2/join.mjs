import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const v = { l: ['a', 'b', 'c'] };
      t.is('default separator', () => M.render('{{ l | join }}', v), 'a,b,c');
      t.is('dash', () => M.render('{{ l | join - }}', v), 'a-b-c');
      t.is('space word', () => M.render('{{ l | join space }}', v), 'a b c');
      t.is('not an array', () => M.render('{{ s | join - }}', { s: 'x' }), 'x');
      t.is('number', () => M.render('{{ s | join - }}', { s: 5 }), '5');
      t.is('empty array', () => M.render('[{{ l | join - }}]', { l: [] }), '[]');
      t.is('escaped', () => M.render('{{ l | join , }}', { l: ['<', '>'] }), '&lt;,&gt;');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

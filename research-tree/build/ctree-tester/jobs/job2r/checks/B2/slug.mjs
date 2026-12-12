import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.is('words', () => M.render('{{ s | slug }}', { s: 'Hello, World!' }), 'hello-world');
      t.is('runs and edges', () => M.render('{{ s | slug }}', { s: '  A  b--c  ' }), 'a-b-c');
      t.is('non-ascii dropped to dash', () => M.render('{{ s | slug }}', { s: 'Caf\u00e9 au lait' }), 'caf-au-lait');
      t.is('number', () => M.render('{{ s | slug }}', { s: 42 }), '42');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const v = { s: 'hELLo wORLD' };
      t.is('upper', () => M.render('{{ s | upper }}', v), 'HELLO WORLD');
      t.is('lower', () => M.render('{{ s | lower }}', v), 'hello world');
      t.is('capitalize', () => M.render('{{ s | capitalize }}', v), 'Hello world');
      t.is('empty', () => M.render('[{{ s | capitalize }}]', { s: '' }), '[]');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

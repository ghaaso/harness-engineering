import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const s = { s: 'Hello World' };
      t.is('cut', () => M.render('{{ s | truncate 5 }}', s), 'Hell\u2026');
      t.is('exact length', () => M.render('{{ s | truncate 11 }}', s), 'Hello World');
      t.is('longer limit', () => M.render('{{ s | truncate 20 }}', s), 'Hello World');
      t.is('one', () => M.render('{{ s | truncate 1 }}', s), '\u2026');
      t.is('not a number', () => M.render('{{ s | truncate x }}', s), 'Hello World');
      t.is('zero', () => M.render('{{ s | truncate 0 }}', s), 'Hello World');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

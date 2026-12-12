import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const s = (v) => M.render('{{v}}', { v }, undefined, { mode: 'shell' });
      t.is('plain', () => s('a b'), "'a b'");
      t.is('single quote', () => s("it's"), "'it'\\''s'");
      t.is('empty', () => s(''), "''");
      t.is('number', () => s(5), "'5'");
      t.is('triple raw', () => M.render('{{{v}}}', { v: "it's" }, undefined, { mode: 'shell' }), "it's");
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const j = (v) => M.render('{{v}}', { v }, undefined, { mode: 'json' });
      t.is('quote', () => j('a"b'), 'a\\"b');
      t.is('backslash', () => j('a\\b'), 'a\\\\b');
      t.is('unicode kept', () => j('caf\u00e9'), 'caf\u00e9');
      t.is('number', () => j(5), '5');
      t.is('triple raw', () => M.render('{{{v}}}', { v: 'a"b' }, undefined, { mode: 'json' }), 'a"b');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.is('two repeats', () => M.render('{{#repeat 2}}a{{/repeat}}-{{#repeat 3}}b{{/repeat}}', {}), 'aa-bbb');
      t.is('a section named repeats', () => M.render('{{#repeats}}x{{/repeats}}', { repeats: [1, 2] }), 'xx');
      t.is('section inside', () => M.render('{{#repeat 2}}{{#l}}{{.}}{{/l}}{{/repeat}}', { l: [1, 2] }), '1212');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

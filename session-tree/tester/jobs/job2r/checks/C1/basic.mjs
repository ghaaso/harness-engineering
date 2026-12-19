import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.is('three times', () => M.render('{{#repeat 3}}ab{{/repeat}}', {}), 'ababab');
      t.is('zero times', () => M.render('{{#repeat 0}}x{{/repeat}}y', {}), 'y');
      t.is('with variable', () => M.render('{{#repeat 2}}{{n}},{{/repeat}}', { n: 7 }), '7,7,');
      t.is('multi-line body: the tag alone on its line goes with it', () => M.render('{{#repeat 2}}\nL\n{{/repeat}}', {}), 'L\nL\n');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

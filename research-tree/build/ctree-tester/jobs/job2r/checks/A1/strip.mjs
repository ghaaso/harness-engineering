import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.is('inline', () => M.render('a{{!-- x }} y --}}b', {}), 'ab');
      t.is('multi-line', () => M.render('a\n{{!--\n line }}\n--}}\nb', {}), 'a\n\nb');
      t.is('two comments', () => M.render('1{{!-- a }} --}}2{{!-- b }} --}}3', {}), '123');
      t.is('tags inside', () => M.render('{{x}}{{!-- {{x}} --}}{{x}}', { x: 'q' }), 'qq');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

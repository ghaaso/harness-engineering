import fs from 'node:fs';
import path from 'node:path';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.is('ordinary comment', () => M.render('{{! note }}x', {}), 'x');
      t.is('unterminated left alone', () => M.render('{{!-- open {{a}} tail', { a: 1 }), ' tail');
      t.is('close alone is text', () => M.render('x --}} y', {}), 'x --}} y');
      t.is('variables', () => M.render('{{a}}', { a: '<' }), '&lt;');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path });
  return t.done();
});

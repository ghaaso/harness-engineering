import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const r = (names, v = { a: 1 }) => M.render('x', v, undefined, { required: names });
      t.is('falsy values are present', () => r(['a', 'b', 'c', 'd'], { a: 0, b: false, c: '', d: null }), 'x');
      t.is('empty list', () => r([]), 'x');
      t.is('no option', () => M.render('x', {}), 'x');
      t.thrown('a string', () => r('a'), (e) => e.code === 'INVALID_OPTION' && e.message.startsWith('mustache: '));
      t.thrown('a number in the list', () => r([1]), (e) => e.code === 'INVALID_OPTION');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

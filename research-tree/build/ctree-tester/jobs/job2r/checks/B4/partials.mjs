import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.thrown('recursive partial', () => M.render('{{>a}}', {}, { a: 'x{{>a}}' }, { maxDepth: { total: 5 } }), (e) => e.code === 'DEPTH_EXCEEDED');
      t.is('partial chain within limit', () => M.render('{{>a}}', {}, { a: '{{>b}}', b: 'y' }, { maxDepth: { total: 3 } }), 'y');
      t.thrown('partial chain over limit', () => M.render('{{>a}}', {}, { a: '{{>b}}', b: 'y' }, { maxDepth: { total: 1 } }), (e) => e.code === 'DEPTH_EXCEEDED');
      for (const bad of [0, -1, 'x', 1.5, null]) {
        t.thrown('invalid ' + JSON.stringify(bad), () => M.render('a', {}, undefined, { maxDepth: bad }), (e) => e.code === 'INVALID_OPTION' && e.message.startsWith('mustache: '));
      }
      t.is('undefined is no limit', () => M.render('a', {}, undefined, { maxDepth: undefined }), 'a');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

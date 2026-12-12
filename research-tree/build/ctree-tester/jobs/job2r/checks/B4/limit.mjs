import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const tpl = '{{#a}}{{#b}}{{#c}}x{{/c}}{{/b}}{{/a}}';
      const v = { a: { b: { c: true } } };
      t.is('at the limit', () => M.render(tpl, v, undefined, { maxDepth: 3 }), 'x');
      t.thrown('over the limit', () => M.render(tpl, v, undefined, { maxDepth: 2 }), (e) => e.code === 'DEPTH_EXCEEDED' && e.message.startsWith('mustache: '));
      t.is('no option', () => M.render(tpl, v), 'x');
      t.is('list items do not add depth', () => M.render('{{#l}}{{#m}}x{{/m}}{{/l}}', { l: [{ m: 1 }, { m: 1 }, { m: 1 }] }, undefined, { maxDepth: 2 }), 'xxx');
      t.is('later render is free', () => M.render(tpl, v, undefined, { maxDepth: 3 }), 'x');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

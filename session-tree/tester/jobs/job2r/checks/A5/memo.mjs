import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      M.compile.clear();
      const f = M.compile('a{{x}}');
      t.ok('same function', f === M.compile('a{{x}}'));
      t.is('renders', () => f({ x: '<' }), 'a&lt;');
      t.is('partials', () => M.compile('{{>p}}')({}, { p: 'P' }), 'P');
      t.eq('size', M.compile.size(), 2);
      M.compile.clear();
      t.eq('size after clear', M.compile.size(), 0);
      t.ok('new function after clear', M.compile('a{{x}}') !== f);
      M.compile.clear();
      for (let i = 0; i < 201; i++) M.compile('t' + i);
      t.ok('bounded', M.compile.size() <= 100);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      M.compile.clear();
      const fn0 = M.compile('t0');
      const fn1 = M.compile('t1');
      for (let i = 2; i < 100; i++) M.compile('t' + i);
      t.eq('full', M.compile.size(), 100);
      fn0({});
      M.compile('t100');
      t.eq('still 100', M.compile.size(), 100);
      t.ok('used one kept', M.compile('t0') === fn0);
      t.ok('least recently used dropped', M.compile('t1') !== fn1);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

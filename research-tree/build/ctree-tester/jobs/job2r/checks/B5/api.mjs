import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      M.setCacheLimit(Infinity);
      M.clearCache();
      t.eq('empty after clear', M.cacheSize(), 0);
      for (let i = 0; i < 4; i++) M.render('k' + i + '{{x}}', {});
      t.eq('four cached', M.cacheSize(), 4);
      M.setCacheLimit(2);
      t.eq('shrunk at once', M.cacheSize(), 2);
      M.clearCache();
      t.eq('cleared', M.cacheSize(), 0);
      for (const bad of [0, -1, 1.5, '3', NaN, null, undefined]) {
        t.thrown('invalid ' + String(bad), () => M.setCacheLimit(bad), (e) => e.code === 'INVALID_OPTION' && e.message.startsWith('mustache: '));
      }
      for (let i = 0; i < 4; i++) M.render('m' + i + '{{x}}', {});
      t.eq('limit kept after a failed set', M.cacheSize(), 2);
      M.setCacheLimit(Infinity);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

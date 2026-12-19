import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const m = M.renderMemo;
      m.clear();
      let count = 0;
      const view = { n: () => ++count };
      t.is('first call', () => m('{{n}}', view), '1');
      t.is('second call', () => m('{{n}}', view), '2');
      t.eq('never cached', m.stats(), { hits: 0, misses: 2, size: 0 });
      m.clear();
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

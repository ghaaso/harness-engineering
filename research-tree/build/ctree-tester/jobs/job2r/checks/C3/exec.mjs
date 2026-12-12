import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const values = ['plain', 'a b', '$(touch /tmp/pwned)', '`id`', "it's", 'a;b', '*', 'new\nline', '-n', '\\', '"dq"', '~', '$HOME'];
      for (const v of values) {
        const cmd = M.render('printf %s {{v}}', { v }, undefined, { mode: 'shell' });
        const r = h.spawn('sh', ['-c', cmd]);
        t.eq('shell word ' + JSON.stringify(v), r.stdout, v);
      }
      t.ok('nothing executed', !h.fs.existsSync('/tmp/pwned'));
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

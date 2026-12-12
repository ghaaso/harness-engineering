import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const dir = h.tmpdir();
      const A = h.path.join(dir, 'a.mustache'), B = h.path.join(dir, 'b.mustache');
      h.fs.writeFileSync(A, '{{#a}}{{b}}{{/a}}');
      h.fs.writeFileSync(B, 'plain {{{c}}}');
      let r = h.node(c.work, ['bin/mustache-lint', A, B]);
      t.eq('status', r.status, 0);
      t.eq('stdout', r.stdout, A + ': ok\n' + B + ': ok\n');
      r = h.node(c.work, ['bin/mustache-lint', '--quiet', A, B]);
      t.eq('quiet status', r.status, 0);
      t.eq('quiet stdout', r.stdout, '');
      r = h.node(c.work, ['bin/mustache-lint', A, '--quiet']);
      t.eq('quiet after the file', r.stdout, '');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

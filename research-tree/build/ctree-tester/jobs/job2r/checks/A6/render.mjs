import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const dir = h.tmpdir();
      h.fs.writeFileSync(h.path.join(dir, 't.mustache'), 'Hi {{n}}!');
      h.fs.writeFileSync(h.path.join(dir, 'd.json'), '{"n":"<x>"}');
      const T = h.path.join(dir, 't.mustache'), D = h.path.join(dir, 'd.json');
      const r = h.node(c.work, ['bin/mustache-json', T, D]);
      t.eq('status', r.status, 0);
      t.eq('stdout is exactly the output', r.stdout, 'Hi &lt;x&gt;!');
      const m = h.node(c.work, ['bin/mustache-json', '--mode', 'html', T, D]);
      t.eq('mode before the files', m.stdout, 'Hi &lt;x&gt;!');
      const m2 = h.node(c.work, ['bin/mustache-json', T, D, '--mode', 'html']);
      t.eq('mode after the files', m2.stdout, 'Hi &lt;x&gt;!');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

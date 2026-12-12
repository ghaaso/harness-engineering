import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const dir = h.tmpdir();
      const T = h.path.join(dir, 't.mustache'), D = h.path.join(dir, 'd.json'), BAD = h.path.join(dir, 'bad.json');
      h.fs.writeFileSync(T, 'Hi {{n}}');
      h.fs.writeFileSync(D, '{"n":"x"}');
      h.fs.writeFileSync(BAD, '{nope');
      const run = (...a) => h.node(c.work, ['bin/mustache-json', ...a]);
      let r = run();
      t.eq('no arguments status', r.status, 64);
      t.ok('usage on stderr', /^usage/.test(r.stderr));
      r = run(h.path.join(dir, 'missing.mustache'), D);
      t.eq('missing template status', r.status, 66);
      t.ok('missing template message', r.stderr.startsWith('mustache: cannot read "'));
      r = run(T, BAD);
      t.eq('bad json status', r.status, 65);
      t.ok('bad json message', r.stderr.startsWith('mustache: invalid JSON in "'));
      r = run(T, D, '--mode', 'nope');
      t.eq('render error status', r.status, 1);
      t.ok('render error message', r.stderr.startsWith('mustache: unknown mode "nope"'));
      t.eq('nothing on stdout after an error', r.stdout, '');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

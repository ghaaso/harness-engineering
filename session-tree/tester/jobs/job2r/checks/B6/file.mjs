import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const dir = h.tmpdir();
      const T = h.path.join(dir, 't.mustache');
      h.fs.writeFileSync(T, 'Hi {{n}}');
      h.fs.writeFileSync(h.path.join(dir, 'u.mustache'), '<%n%>');
      t.is('renders', () => M.renderFile(T, { n: '<' }), 'Hi &lt;');
      t.is('config mode', () => M.renderFile(T, { n: 'a b' }, { config: { mode: 'html' } }), 'Hi a b');
      t.is('config tags', () => M.renderFile(h.path.join(dir, 'u.mustache'), { n: 'z' }, { config: { tags: ['<%', '%>'] } }), 'z');
      t.thrown('missing file', () => M.renderFile(h.path.join(dir, 'none.mustache'), {}), (e) => e.code === 'FILE_NOT_FOUND' && e.message === 'mustache: file not found: "' + h.path.join(dir, 'none.mustache') + '"');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

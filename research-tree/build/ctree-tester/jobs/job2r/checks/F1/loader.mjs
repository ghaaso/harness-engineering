import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const dir = h.copyWork(c.work);
      const ext = h.path.join(dir, 'lib', 'ext');
      for (const f of h.fs.readdirSync(ext)) if (f.endsWith('.js')) h.fs.rmSync(h.path.join(ext, f));
      h.fs.writeFileSync(h.path.join(ext, 'b-two.js'), "module.exports = function (M) { M.order = (M.order || []).concat('b'); };");
      h.fs.writeFileSync(h.path.join(ext, 'a-one.js'), "module.exports = function (M) { M.order = (M.order || []).concat('a'); M.seen = true; };");
      h.fs.writeFileSync(h.path.join(ext, 'notes.txt'), "module.exports = function () { throw new Error('not loaded'); };");
      const L = h.loadLib(dir);
      t.eq('extensions list', L.extensions, ['a-one', 'b-two']);
      t.eq('call order', L.order, ['a', 'b']);
      t.ok('extension got the library', L.seen === true);
      t.is('still renders', () => L.render('{{a}}', { a: '<' }), '&lt;');
      const dir2 = h.copyWork(c.work);
      const ext2 = h.path.join(dir2, 'lib', 'ext');
      for (const f of h.fs.readdirSync(ext2)) h.fs.rmSync(h.path.join(ext2, f), { recursive: true, force: true });
      h.fs.writeFileSync(h.path.join(ext2, 'a-bad.js'), "module.exports = function () { throw new Error('x'); };");
      h.fs.writeFileSync(h.path.join(ext2, 'z-later.js'), "module.exports = function () { globalThis.__f1Later = true; };");
      globalThis.__f1Later = false;
      t.thrown('a failing extension stops the loading', () => h.loadLib(dir2), (e) => /a-bad/.test(e.message));
      t.eq('the later extensions are not loaded', globalThis.__f1Later, false);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

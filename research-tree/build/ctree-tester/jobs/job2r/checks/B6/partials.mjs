import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const dir = h.tmpdir();
      const P = h.path.join(dir, 'p');
      h.fs.mkdirSync(P);
      h.fs.writeFileSync(h.path.join(P, 'header.mustache'), 'H:{{t}}');
      h.fs.writeFileSync(h.path.join(P, 'footer.mustache'), 'F{{>sub}}');
      h.fs.writeFileSync(h.path.join(P, 'sub.mustache'), 'S');
      h.fs.mkdirSync(h.path.join(P, 'sub'));
      h.fs.writeFileSync(h.path.join(P, 'sub', 'x.mustache'), 'X');
      h.fs.writeFileSync(h.path.join(dir, 'secret.mustache'), 'SECRET');
      const T = h.path.join(dir, 't.mustache');
      const render = (tpl, opt = { partialsDir: P }) => { h.fs.writeFileSync(T, tpl); return M.renderFile(T, { t: 'x' }, opt); };
      t.is('partials from the directory', () => render('{{>header}}|{{>footer}}'), 'H:x|FS');
      t.is('missing partial is empty', () => render('[{{>nothing}}]'), '[]');
      t.is('no partialsDir', () => render('[{{>header}}]', {}), '[]');
      t.is('parent directory refused', () => render('[{{>../secret}}]'), '[]');
      t.is('slash refused', () => render('[{{>sub/x}}]'), '[]');
      t.is('dot name refused', () => render('[{{>.hidden}}]'), '[]');
      t.is('parent directory refused, nested names allowed', () => render('[{{>../secret}}]', { partialsDir: P, partialsNested: true }), '[]');
      t.is('empty segment refused', () => render('[{{>sub//x}}]', { partialsDir: P, partialsNested: true }), '[]');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const p = JSON.parse(h.fs.readFileSync(h.path.join(c.work, 'package.json'), 'utf8'));
      t.ok('main', /^(\.\/)?lib\/index\.js$/.test(p.main));
      t.ok('exports require', /^(\.\/)?lib\/index\.js$/.test(p.exports['.'].require));
      t.eq('exports import kept', p.exports['.'].import, './mustache.mjs');
      t.ok('docs file', /^# Extensions/.test(h.fs.readFileSync(h.path.join(c.work, 'docs', 'EXTENSIONS.md'), 'utf8')));
      t.is('render unchanged', () => M.render('Hi {{n}} {{{n}}}', { n: '<x>' }), 'Hi &lt;x&gt; <x>');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

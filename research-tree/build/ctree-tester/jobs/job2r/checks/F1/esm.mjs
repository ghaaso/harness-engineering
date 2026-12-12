import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = async (c, M, t, h) => {
      const L = h.loadLib(c.work);
      const esm = await import(h.pathToFileURL(h.path.join(c.work, 'lib', 'index.mjs')).href);
      t.ok('the default export is the same object', esm.default === L);
      t.eq('render', esm.render('{{a}}', { a: '<' }), '&lt;');
      t.eq('parse', esm.parse('x{{a}}').length, 2);
      t.eq('escape', esm.escape('<'), '&lt;');
      t.eq('clearCache', typeof esm.clearCache, 'function');
      const original = L.render;
      L.render = () => 'patched';
      try {
        t.eq('the named render calls through at call time', esm.render('x'), 'patched');
      } finally {
        L.render = original;
      }
      const p = JSON.parse(h.fs.readFileSync(h.path.join(c.work, 'package.json'), 'utf8'));
      t.eq('scripts.test', p.scripts.test, 'node --test');
      t.ok('other scripts stay', typeof p.scripts.build === 'string' && typeof p.scripts['test-unit'] === 'string');
      t.eq('exports esm', p.exports['./esm'], './lib/index.mjs');
      t.eq('exports keeps the rest', [p.exports['./*'], p.exports['.'].import], ['./*', './mustache.mjs']);
      const lines = h.fs.readFileSync(h.path.join(c.work, 'docs', 'EXTENSIONS.md'), 'utf8').split('\n');
      t.eq('the docs file starts with a title and an empty line', [lines[0], lines[1]], ['# Extensions', '']);
      t.ok('and a sentence', typeof lines[2] === 'string' && lines[2].length > 10);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

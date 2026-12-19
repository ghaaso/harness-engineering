import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.is('object', () => M.render('{{{ o | json }}}', { o: { a: [1, 'x'] } }), '{"a":[1,"x"]}');
      t.is('string', () => M.render('{{{ o | json }}}', { o: 'a"b' }), '"a\\"b"');
      t.is('number', () => M.render('{{{ o | json }}}', { o: 3 }), '3');
      t.is('null skipped', () => M.render('[{{{ o | json }}}]', { o: null }), '[]');
      t.is('escaped tag', () => M.render('{{ o | json }}', { o: { a: 1 } }), '{&quot;a&quot;:1}');
      t.is('a width that is not allowed', () => M.render('{{{ o | json 11 }}}{{{ o | json x }}}{{{ o | json 0 }}}', { o: [1] }), '[1][1][1]');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

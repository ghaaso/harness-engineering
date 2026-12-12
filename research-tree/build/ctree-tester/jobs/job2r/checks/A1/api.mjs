import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.is('strip', () => M.stripBlockComments('a{{!-- x --}}b'), 'ab');
      t.is('strip with tags', () => M.stripBlockComments('<%!-- x --%>y{{!-- z --}}', ['<%', '%>']), 'y{{!-- z --}}');
      t.is('strip with options', () => M.stripBlockComments('{{!-- a {{!-- b --}} c --}}d', undefined, { nested: true }), 'd');
      t.is('unterminated nested opening stays text', () => M.stripBlockComments('{{!-- {{!-- x --}}y', undefined, { nested: true }), '{{!-- y');
      t.thrown('strip checks the options', () => M.stripBlockComments('a', undefined, { nested: 1 }), (e) => e.code === 'INVALID_OPTION');
      t.eq('list', M.blockComments('a\n{{!-- x --}}b{{!--\ny--}}'), [{ text: ' x ', line: 2, start: 2, end: 14 }, { text: '\ny', line: 2, start: 15, end: 26 }]);
      t.eq('list with tags', M.blockComments('<%!--q--%>', ['<%', '%>']), [{ text: 'q', line: 1, start: 0, end: 10 }]);
      t.eq('list is empty without comments', M.blockComments('plain {{x}}'), []);
      t.is('custom delimiters in a render', () => M.render('<%!-- x --%>a{{!-- y --}}', {}, undefined, { tags: ['<%', '%>'] }), 'a{{!-- y --}}');
      t.is('array form of the config', () => M.render('<%!-- x --%>a', {}, undefined, ['<%', '%>']), 'a');
      const partials = { p: 'x{{!-- y }} w --}}z' };
      t.is('partial from an object', () => M.render('{{>p}}', {}, partials), 'xz');
      t.eq('the object itself is unchanged', partials, { p: 'x{{!-- y }} w --}}z' });
      t.is('partial from a function', () => M.render('{{>p}}', {}, (name) => 'q{{!-- ' + name + ' }} --}}'), 'q');
      t.is('partial that is not a string', () => M.render('{{>p}}', {}, { p: null }), '');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

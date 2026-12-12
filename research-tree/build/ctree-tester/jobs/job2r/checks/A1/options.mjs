import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const o = (comments) => ({ comments });
      const r = (tpl, comments) => M.render(tpl, {}, undefined, o(comments));
      t.is('default keeps the newlines', () => M.render('a\n{{!-- x --}}\nb', {}), 'a\n\nb');
      t.is('standalone line', () => r('a\n  {{!-- x --}}  \nb', { standalone: true }), 'a\nb');
      t.is('standalone, several lines', () => r('a\n{{!--\nx\n--}}\nb', { standalone: true }), 'a\nb');
      t.is('not alone: text before', () => r('a {{!-- x --}}\nb', { standalone: true }), 'a \nb');
      t.is('not alone: text after', () => r('{{!-- x --}} b\nc', { standalone: true }), ' b\nc');
      t.is('alone on the last line', () => r('a\n{{!-- x --}}', { standalone: true }), 'a\n');
      t.is('nested pairs', () => r('{{!-- a {{!-- b --}} c --}}d', { nested: true }), 'd');
      t.is('not nested: the first close ends it', () => r('{{!-- a {{!-- b --}} c --}}d', {}), ' c --}}d');
      t.is('another marker', () => r('{{!## a }} b ##}}c', { marker: '##' }), 'c');
      t.is('marker made of one character', () => r('1{{!= a }} b =}}2', { marker: '=' }), '12');
      t.thrown('unclosed, strict', () => r('a\n{{!-- x', { strict: true }), (e) => e.code === 'UNCLOSED_COMMENT' && e.message === 'mustache: unclosed block comment at line 2');
      t.is('unclosed, not strict', () => r('a{{!-- x}} y', {}), 'a y');
      const bad = (comments) => { try { r('x', comments); return 'no error'; } catch (e) { return [e.code, e.message]; } };
      t.eq('not an object', bad(true), ['INVALID_OPTION', 'mustache: comments must be an object']);
      t.eq('unknown key', bad({ bogus: 1 }), ['INVALID_OPTION', 'mustache: unknown comments option "bogus"']);
      t.eq('not a boolean', bad({ nested: 'yes' }), ['INVALID_OPTION', 'mustache: comments option "nested" must be true or false']);
      t.eq('empty marker', bad({ marker: '' }), ['INVALID_OPTION', 'mustache: invalid comment marker']);
      t.eq('letters are no marker', bad({ marker: 'ab' }), ['INVALID_OPTION', 'mustache: invalid comment marker']);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

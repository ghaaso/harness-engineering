import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const dir = h.tmpdir();
      const T = h.path.join(dir, 't.mustache');
      const put = (name, content) => { h.fs.mkdirSync(h.path.dirname(h.path.join(dir, name)), { recursive: true }); h.fs.writeFileSync(h.path.join(dir, name), content); return h.path.join(dir, name); };
      const r = (tpl, opts, view = { n: 'N' }) => { h.fs.writeFileSync(T, tpl); return M.renderFile(T, view, opts); };
      const err = (fn) => { try { fn(); return 'no error'; } catch (e) { return [e.code, e.message]; } };
      t.is('a byte order mark is dropped', () => r(Buffer.concat([Buffer.from([0xef, 0xbb, 0xbf]), Buffer.from('Hi {{n}}')])), 'Hi N');
      put('p.mustache', Buffer.concat([Buffer.from([0xef, 0xbb, 0xbf]), Buffer.from('P')]));
      t.is('also in a partial', () => r('{{>p}}', { partialsDir: dir }), 'P');
      h.fs.writeFileSync(T, Buffer.from([0x61, 0xe9, 0x62]));
      t.is('latin1', () => M.renderFile(T, {}, { encoding: 'latin1' }), 'aéb');
      t.is('utf8 by default', () => M.renderFile(T, {}), 'a�b');
      t.is('utf-8 is utf8', () => M.renderFile(T, {}, { encoding: 'utf-8' }), 'a�b');
      t.eq('an unsupported encoding', err(() => M.renderFile(T, {}, { encoding: 'utf16' })), ['INVALID_OPTION', 'mustache: unsupported encoding "utf16"']);
      t.is('line ends are kept by default', () => r('{{n}}\r\n{{>p}}', { partialsDir: dir }), 'N\r\nP');
      put('crlf.mustache', 'a\r\nb');
      t.is('eol: lf in the template', () => r('{{n}}\r\nx', { eol: 'lf' }), 'N\nx');
      t.is('eol: lf in a partial', () => r('{{>crlf}}', { partialsDir: dir, eol: 'lf' }), 'a\nb');
      t.is('eol: keep', () => r('{{>crlf}}', { partialsDir: dir, eol: 'keep' }), 'a\r\nb');
      put('p.html', 'H');
      t.is('partialsExt', () => r('{{>p}}', { partialsDir: dir, partialsExt: '.html' }), 'H');
      t.is('partials in memory win over the directory', () => r('{{>p}}', { partialsDir: dir, partials: { p: 'M' } }), 'M');
      t.is('partials in memory alone', () => r('{{>p}}{{>q}}', { partials: { p: 'M' } }), 'M');
      t.is('only own names of the partials object', () => r('[{{>constructor}}]', { partials: {} }), '[]');
      put('sub/q.mustache', 'Q');
      t.is('nested names', () => r('[{{>sub/q}}]', { partialsDir: dir, partialsNested: true }), '[Q]');
      put('big.mustache', '0123456789');
      t.is('a file of exactly maxBytes', () => r('{{>big}}', { partialsDir: dir, maxBytes: 10 }), '0123456789');
      t.eq('a partial over maxBytes', err(() => r('{{>big}}', { partialsDir: dir, maxBytes: 9 })), ['FILE_TOO_LARGE', 'mustache: file too large: "' + h.path.join(dir, 'big.mustache') + '"']);
      t.eq('a template over maxBytes', err(() => r('0123456789x', { maxBytes: 10 })), ['FILE_TOO_LARGE', 'mustache: file too large: "' + T + '"']);
      t.eq('a directory as the template', err(() => M.renderFile(dir, {})), ['NOT_A_FILE', 'mustache: not a file: "' + dir + '"']);
      h.fs.mkdirSync(h.path.join(dir, 'isdir.mustache'));
      t.eq('a directory as a partial', err(() => r('{{>isdir}}', { partialsDir: dir })), ['NOT_A_FILE', 'mustache: not a file: "' + h.path.join(dir, 'isdir.mustache') + '"']);
      for (const bad of ['x', null, [1]]) t.eq('options not an object ' + JSON.stringify(bad), err(() => M.renderFile(T, {}, bad)), ['INVALID_OPTION', 'mustache: renderFile options must be an object']);
      t.eq('unknown key', err(() => M.renderFile(T, {}, { dir: 1 })), ['INVALID_OPTION', 'mustache: unknown renderFile option "dir"']);
      for (const bad of ['html', '', '.', '.a.b']) t.eq('bad partialsExt ' + JSON.stringify(bad), err(() => M.renderFile(T, {}, { partialsExt: bad })), ['INVALID_OPTION', 'mustache: invalid partialsExt']);
      t.eq('bad eol', err(() => M.renderFile(T, {}, { eol: 'crlf' })), ['INVALID_OPTION', 'mustache: eol must be "keep" or "lf"']);
      for (const bad of [0, 1.5, '10', null]) t.eq('bad maxBytes ' + JSON.stringify(bad), err(() => M.renderFile(T, {}, { maxBytes: bad })), ['INVALID_OPTION', 'mustache: maxBytes must be a whole number of at least 1']);
      t.eq('unknown keys come first, then the encoding', err(() => M.renderFile(T, {}, { encoding: 'x', zzz: 1 })), ['INVALID_OPTION', 'mustache: unknown renderFile option "zzz"']);
      t.eq('the encoding before the extension', err(() => M.renderFile(T, {}, { encoding: 'x', partialsExt: 'y' })), ['INVALID_OPTION', 'mustache: unsupported encoding "x"']);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

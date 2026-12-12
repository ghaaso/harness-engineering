import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = async (c, M, t, h) => {
      const dir = h.tmpdir();
      const T = h.path.join(dir, 't.mustache');
      const P = h.path.join(dir, 'p.mustache');
      h.fs.writeFileSync(T, 'one {{>p}}');
      h.fs.writeFileSync(P, 'P');
      const R = M.renderFile;
      const opts = { cache: true, partialsDir: dir };
      R.clear();
      t.eq('empty', R.stats(), { reads: 0, hits: 0, size: 0 });
      t.is('render', () => R(T, {}, opts), 'one P');
      t.eq('the template and the partial were read', R.stats(), { reads: 2, hits: 0, size: 2 });
      t.is('again', () => R(T, {}, opts), 'one P');
      t.eq('both came from the cache', R.stats(), { reads: 2, hits: 2, size: 2 });
      const before = h.fs.statSync(T);
      h.fs.writeFileSync(T, 'changed {{>p}}');
      h.fs.utimesSync(T, before.atimeMs / 1000, before.mtimeMs / 1000);
      t.is('a changed file is read again', () => R(T, {}, opts), 'changed P');
      t.eq('counted', R.stats(), { reads: 3, hits: 3, size: 2 });
      t.is('another line end setting is another entry', () => R(T, {}, { ...opts, eol: 'lf' }), 'changed P');
      t.eq('read again', [R.stats().reads, R.stats().hits], [5, 3]);
      R.clear();
      t.is('without the option nothing is cached', () => R(T, {}, { partialsDir: dir }), 'changed P');
      t.is('and again', () => R(T, {}, { partialsDir: dir }), 'changed P');
      t.eq('two renders, four reads, no cache', R.stats(), { reads: 4, hits: 0, size: 0 });
      R.clear();
      R(T, {}, opts);
      h.fs.rmSync(T);
      t.thrown('a removed file, though cached', () => R(T, {}, opts), (e) => e.code === 'FILE_NOT_FOUND' && e.message === 'mustache: file not found: "' + T + '"');
      R.clear();
      t.eq('clear resets', R.stats(), { reads: 0, hits: 0, size: 0 });
      h.fs.writeFileSync(T, 'async {{n}}');
      const promise = M.renderFileAsync(T, { n: 1 }, { partialsDir: dir });
      t.ok('a promise', promise instanceof Promise);
      t.eq('async result', await promise, 'async 1');
      const rej = async (fn) => { try { await fn(); return 'resolved'; } catch (e) { return [e.code, e.message]; } };
      t.eq('async, missing file', await rej(() => M.renderFileAsync(h.path.join(dir, 'none.mustache'), {})), ['FILE_NOT_FOUND', 'mustache: file not found: "' + h.path.join(dir, 'none.mustache') + '"']);
      t.eq('async, bad options rejects', await rej(() => M.renderFileAsync(T, {}, { eol: 'x' })), ['INVALID_OPTION', 'mustache: eol must be "keep" or "lf"']);
      t.eq('async, a render error rejects', await rej(() => M.renderFileAsync(T, {}, { config: { mode: 'nope' } })), ['UNKNOWN_MODE', 'mustache: unknown mode "nope"']);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

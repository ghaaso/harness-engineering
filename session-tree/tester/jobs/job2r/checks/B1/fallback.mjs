import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.is('undefined', () => M.render('{{a ?? none}}', {}), 'none');
      t.is('empty string', () => M.render('{{a ?? none}}', { a: '' }), 'none');
      t.is('null', () => M.render('{{a ?? none}}', { a: null }), 'none');
      t.is('false', () => M.render('{{a ?? none}}', { a: false }), 'none');
      t.is('zero', () => M.render('{{a ?? none}}', { a: 0 }), 'none');
      t.is('raw fallback', () => M.render('{{x ?? <none>}}', {}), '<none>');
      t.is('question mark inside', () => M.render('{{x ?? a?b}}', {}), 'a?b');
      t.is('trimmed', () => M.render('[{{x ??   spaced   }}]', {}), '[spaced]');
      t.is('dotted missing', () => M.render('{{u.name ?? anon}}', { u: {} }), 'anon');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

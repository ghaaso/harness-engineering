import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const s = (tpl, v, cfg = { strict: true }) => M.render(tpl, v, undefined, cfg);
      t.is('null is empty', () => s('[{{a}}]', { a: null }), '[]');
      t.is('zero', () => s('{{a}}', { a: 0 }), '0');
      t.is('false', () => s('{{a}}', { a: false }), 'false');
      t.is('empty string', () => s('[{{a}}]', { a: '' }), '[]');
      t.is('sections not affected', () => s('{{#m}}x{{/m}}{{^m}}y{{/m}}', {}), 'y');
      t.is('parent context', () => s('{{#o}}{{top}}{{/o}}', { top: 't', o: {} }), 't');
      t.is('not strict', () => s('[{{a}}]', {}, {}), '[]');
      t.is('strict false', () => s('[{{a}}]', {}, { strict: false }), '[]');
      t.is('no config', () => M.render('[{{a}}]', {}), '[]');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

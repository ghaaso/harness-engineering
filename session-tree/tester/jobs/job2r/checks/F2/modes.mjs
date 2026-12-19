import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      M.registry.escapers.up = (s) => String(s).toUpperCase();
      t.is('custom mode', () => M.render('{{x}}|{{{x}}}', { x: 'a<' }, undefined, { mode: 'up' }), 'A<|a<');
      t.is('html default', () => M.render('{{x}}', { x: '<&>' }), '&lt;&amp;&gt;');
      t.is('html mode', () => M.render('{{x}}', { x: '<' }, undefined, { mode: 'html' }), '&lt;');
      t.is('number', () => M.render('{{x}}', { x: 5 }, undefined, { mode: 'up' }), '5');
      t.is('tags kept', () => M.render('<%x%>', { x: 'a' }, undefined, { mode: 'up', tags: ['<%', '%>'] }), 'A');
      t.is('array config', () => M.render('<%x%>', { x: '<' }, undefined, ['<%', '%>']), '&lt;');
      t.thrown('unknown mode', () => M.render('a', {}, undefined, { mode: 'nope' }), (e) => e.message === 'mustache: unknown mode "nope"');
      delete M.registry.escapers.up;
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const u = (tpl, v, urlOptions) => M.render(tpl, v, undefined, { mode: 'url', urlOptions });
      t.is('plus for spaces', () => u('{{q}}', { q: 'a b+c' }, { space: 'plus' }), 'a+b%2Bc');
      t.is('percent is the default', () => u('{{q}}', { q: 'a b' }, { space: 'percent' }), 'a%20b');
      t.is('keep a slash', () => u('{{q}}', { q: 'a/b c' }, { keep: '/' }), 'a/b%20c');
      t.is('keep two characters', () => u('{{q}}', { q: 'a:/b?c' }, { keep: ':/' }), 'a:/b%3Fc');
      t.is('strict', () => u('{{q}}', { q: "it's (x)!*" }, { strict: true }), 'it%27s%20%28x%29%21%2A');
      t.is('strict and keep', () => u('{{q}}', { q: 'a!' }, { strict: true, keep: '!' }), 'a!');
      t.is('lone surrogate', () => u('{{q}}', { q: '\ud800x' }), '%EF%BF%BDx');
      t.is('array value', () => u('{{q}}', { q: ['a b', 'c'] }), 'a%20b%2Cc');
      t.is('boolean value', () => u('{{q}}', { q: true }), 'true');
      const bad = (urlOptions, mode = 'url') => { try { M.render('x', {}, undefined, { mode, urlOptions }); return 'no error'; } catch (e) { return [e.code, e.message]; } };
      t.eq('unknown key', bad({ x: 1 }), ['INVALID_OPTION', 'mustache: unknown url option "x"']);
      t.eq('bad space', bad({ space: 'both' }), ['INVALID_OPTION', 'mustache: url option "space" must be "percent" or "plus"']);
      t.eq('keep not a string', bad({ keep: 5 }), ['INVALID_OPTION', 'mustache: url option "keep" must be a string']);
      t.eq('keep a letter', bad({ keep: 'a' }), ['INVALID_OPTION', 'mustache: invalid url keep character "a"']);
      t.eq('bad strict', bad({ strict: 1 }), ['INVALID_OPTION', 'mustache: url option "strict" must be true or false']);
      t.eq('not an object', bad('x'), ['INVALID_OPTION', 'mustache: urlOptions must be an object']);
      t.eq('ignored in another mode', bad({ x: 1 }, 'html'), 'no error');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const j = (v, jsonOptions, mode = 'json') => M.render('{{v}}', { v }, undefined, { mode, jsonOptions });
      t.is('plain by default', () => j('café </a> 😀'), 'café </a> 😀');
      t.is('ascii', () => j('café 😀', { ascii: true }), 'caf\\u00e9 \\ud83d\\ude00');
      t.is('ascii leaves ASCII', () => j('a"b', { ascii: true }), 'a\\"b');
      t.is('slash', () => j('a/b</a>', { slash: true }), 'a\\/b<\\/a>');
      t.is('html', () => j('<a&b>', { html: true }), '\\u003ca\\u0026b\\u003e');
      t.is('html also escapes the line separators', () => j('a b ', { html: true }), 'a\\u2028b\\u2029');
      t.is('controls', () => j('a\u007fb\u0085c', { controls: true }), 'a\\u007fb\\u0085c');
      t.is('without controls', () => j('a\u007fb'), 'a\u007fb');
      t.is('two options together', () => j('é/<', { ascii: true, slash: true }), '\\u00e9\\/<');
      t.is('all four', () => j('é/<\u007f', { ascii: true, slash: true, html: true, controls: true }), '\\u00e9\\/\\u003c\\u007f');
      t.is('false is off', () => j('é', { ascii: false }), 'é');
      t.is('round trip with ascii', () => JSON.parse('"' + j('café 😀  ', { ascii: true, html: true }) + '"'), 'café 😀  ');
      t.is('triple tags stay raw', () => M.render('{{{v}}}', { v: '"é' }, undefined, { mode: 'json', jsonOptions: { ascii: true } }), '"é');
      t.is('tags and the option', () => M.render('<%v%>', { v: 'é' }, undefined, { mode: 'json', tags: ['<%', '%>'], jsonOptions: { ascii: true } }), '\\u00e9');
      const bad = (jsonOptions, mode = 'json') => { try { M.render('x', {}, undefined, { mode, jsonOptions }); return 'no error'; } catch (e) { return [e.code, e.message]; } };
      t.eq('not an object', bad('x'), ['INVALID_OPTION', 'mustache: jsonOptions must be an object']);
      t.eq('null', bad(null), ['INVALID_OPTION', 'mustache: jsonOptions must be an object']);
      t.eq('unknown key', bad({ x: 1 }), ['INVALID_OPTION', 'mustache: unknown json option "x"']);
      t.eq('not a boolean', bad({ slash: 'yes' }), ['INVALID_OPTION', 'mustache: json option "slash" must be true or false']);
      t.eq('ignored in another mode', bad({ x: 1 }, 'html'), 'no error');
      t.is('ignored without a mode', () => M.render('x', {}, undefined, { jsonOptions: { x: 1 } }), 'x');
      t.is('maxLength cuts', () => j('abcdef', { maxLength: 3 }), 'abc…');
      t.is('maxLength, short enough', () => j('abc', { maxLength: 3 }), 'abc');
      t.is('maxLength counts characters, not code units', () => j('\ud83d\ude00\ud83d\ude00\ud83d\ude00', { maxLength: 2 }), '\ud83d\ude00\ud83d\ude00…');
      t.is('maxLength before the escapes', () => j('a"bcd', { maxLength: 2, ascii: true }), 'a\\"\\u2026');
      t.is('maxLength with raw tags is not used', () => M.render('{{{v}}}', { v: 'abcdef' }, undefined, { mode: 'json', jsonOptions: { maxLength: 3 } }), 'abcdef');
      for (const v of [0, -1, 1.5, '3', null]) t.eq('invalid maxLength ' + JSON.stringify(v), bad({ maxLength: v }), ['INVALID_OPTION', 'mustache: json option "maxLength" must be a whole number of at least 1']);
      t.eq('the booleans are checked before maxLength', bad({ maxLength: 0, ascii: 1 }), ['INVALID_OPTION', 'mustache: json option "ascii" must be true or false']);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

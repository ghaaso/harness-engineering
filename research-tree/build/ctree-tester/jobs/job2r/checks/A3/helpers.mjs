import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.is('encode', () => M.url.encode('a b', { space: 'plus' }), 'a+b');
      t.thrown('encode checks the options', () => M.url.encode('a', { x: 1 }), (e) => e.code === 'INVALID_OPTION');
      t.is('decode', () => M.url.decode('a%20b+c'), 'a b+c');
      t.is('decode with plus', () => M.url.decode('a%20b+c', { space: 'plus' }), 'a b c');
      t.is('decode of bad text', () => M.url.decode('%E0%A4%A'), '%E0%A4%A');
      t.is('urlencode', () => M.render('{{{ s | urlencode }}}', { s: 'a b/c' }), 'a%20b%2Fc');
      t.is('urlencode plus strict', () => M.render("{{{ s | urlencode plus strict }}}", { s: "a b'" }), 'a+b%27');
      t.is('urldecode', () => M.render('{{{ s | urldecode }}}', { s: 'a%2Fb' }), 'a/b');
      t.is('urldecode plus', () => M.render('{{{ s | urldecode plus }}}', { s: 'a+b' }), 'a b');
      t.is('urldecode of bad text', () => M.render('{{{ s | urldecode }}}', { s: '100%' }), '100%');
      const p = { a: 1, b: ['x y', 'z'], c: null, d: undefined, 'e f': 'g;h' };
      t.is('qs', () => M.render('{{{ p | qs }}}', { p }), 'a=1&b=x%20y&b=z&e%20f=g%3Bh');
      t.is('qs of a string', () => M.render('{{{ p | qs }}}', { p: 'str' }), 'str');
      t.is('qs of an array', () => M.render('{{{ p | qs }}}', { p: [1, 2] }), '1,2');
      t.is('qs of nothing', () => M.render('[{{{ p | qs }}}]', {}), '[]');
      const q = (s, o) => JSON.parse(JSON.stringify(M.url.parse(s, o)));
      t.eq('parse', q('?a=1&b=x%20y&b=z&c&d=&&e=%2B+'), { a: '1', b: ['x y', 'z'], c: '', d: '', e: '++' });
      t.eq('parse with plus', q('e=%2B+', { space: 'plus' }), { e: '+ ' });
      t.eq('a key three times', q('k=1&k=2&k=3'), { k: ['1', '2', '3'] });
      t.eq('a key with = in the value', q('k=a=b'), { k: 'a=b' });
      t.eq('an encoded key', q('a%20b=1'), { 'a b': '1' });
      t.eq('nothing to parse', [q(''), q('?'), q('&&')], [{}, {}, {}]);
      t.thrown('parse checks the options', () => M.url.parse('a=1', { x: 1 }), (e) => e.code === 'INVALID_OPTION');
      t.is('qsparse feeds a section', () => M.render('{{#q | qsparse}}{{a}}-{{b}}{{/q | qsparse}}', { q: 'a=1&b=2' }), '1-2');
      t.is('qsparse plus', () => M.render('{{#q | qsparse plus}}{{{a}}}{{/q | qsparse plus}}', { q: 'a=x+y' }), 'x y');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

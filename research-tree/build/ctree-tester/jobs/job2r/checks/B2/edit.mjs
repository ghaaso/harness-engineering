import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const f = (tag, v) => M.render('{{{ v | ' + tag + ' }}}', { v });
      t.is('replace all', () => f('replace a b', 'banana'), 'bbnbnb');
      t.is('replace with quoted words', () => f('replace "a b" _', 'xa by a b'), 'x_y _');
      t.is('replace is literal', () => f('replace . -', 'a.b.c'), 'a-b-c');
      t.is('replace without a new text deletes', () => f('replace a', 'banana'), 'bnn');
      t.is('replace with nothing to find', () => f('replace "" x', 'abc'), 'abc');
      t.is('reverse', () => f('reverse', 'abc'), 'cba');
      t.is('reverse keeps surrogate pairs', () => f('reverse', 'ab\ud83d\ude00'), '\ud83d\ude00ba');
      t.is('wrap', () => f('wrap 10', 'the quick brown fox'), 'the quick\nbrown fox');
      t.is('wrap fits exactly', () => f('wrap 9', 'the quick brown fox'), 'the quick\nbrown fox');
      t.is('wrap keeps a long word whole', () => f('wrap 3', 'a elephant b'), 'a\nelephant\nb');
      t.is('wrap keeps the lines of the text', () => f('wrap 20', 'one two\nthree'), 'one two\nthree');
      t.is('wrap squeezes the spaces', () => f('wrap 20', 'a   b'), 'a b');
      t.is('wrap, bad width', () => f('wrap 0', 'a  b'), 'a  b');
      t.is('truncatewords', () => f('truncatewords 2', 'a  b c d'), 'a b\u2026');
      t.is('truncatewords, short enough: untouched', () => f('truncatewords 3', 'a  b c'), 'a  b c');
      t.is('truncatewords, bad count', () => f('truncatewords 0', 'a  b c'), 'a  b c');
      t.is('striptags', () => f('striptags', 'a <b class="x">b</b> <br/>c'), 'a b c');
      t.is('striptags leaves a lone <', () => f('striptags', '1 < 2'), '1 < 2');
      t.is('default replaces an empty string', () => f('default "n/a"', ''), 'n/a');
      t.is('default keeps a value', () => f('default x', 'v'), 'v');
      t.is('default keeps zero', () => f('default x', 0), '0');
      t.is('default without text', () => M.render('[{{{ v | default }}}]', { v: '' }), '[]');
      t.is('default does not replace a missing value', () => M.render('[{{{ v | default x }}}]', {}), '[]');
      for (const name of ['truncate', 'slug', 'padstart', 'padend', 'center', 'repeat', 'indent', 'replace', 'reverse', 'wrap', 'truncatewords', 'striptags', 'default']) {
        t.ok('listed ' + name, M.registry.filterNames().includes(name));
      }
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

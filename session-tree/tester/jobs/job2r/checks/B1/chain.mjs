import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const r = (tpl, v = {}, cfg) => M.render(tpl, v, undefined, cfg);
      t.is('first name wins', () => r('{{a ?? b ?? text}}', { a: 1, b: 2 }), '1');
      t.is('second name', () => r('{{a ?? b ?? text}}', { b: 2 }), '2');
      t.is('falsy names are skipped', () => r('{{a ?? b ?? c ?? text}}', { a: 0, b: '', c: false }), 'text');
      t.is('last is text, as written', () => r('{{a ?? b ?? two  words}}'), 'two  words');
      t.is('the text may look like a name', () => r('{{a ?? b}}', { b: 'B' }), 'b');
      t.is('empty text', () => r('[{{a ??}}]'), '[]');
      t.is('empty text after a name', () => r('[{{a ?? b ??}}]', { b: 3 }), '[3]');
      t.is('spaces around the parts are trimmed', () => r('[{{  a  ??  b  ??   t   }}]', { b: 1 }), '[1]');
      t.is('dotted names', () => r('{{u.name ?? u.nick ?? anon}}', { u: { nick: 'N' } }), 'N');
      t.is('an array: empty is falsy', () => r('{{l ?? none}}', { l: [] }), 'none');
      t.is('an array: not empty is its string form', () => r('{{l ?? none}}', { l: ['x', 'y'] }), 'x,y');
      t.is('NaN is falsy', () => r('{{n ?? none}}', { n: NaN }), 'none');
      t.is('a number', () => r('{{n ?? none}}', { n: 7 }), '7');
      t.is('a function value', () => r('{{f ?? none}}', { f: () => 'called' }), 'called');
      t.is('in a section', () => r('{{#l}}{{n ?? x}}{{/l}}', { l: [{ n: 1 }, {}, { n: 3 }] }), '1x3');
      t.is('parent context', () => r('{{#o}}{{top ?? x}}{{/o}}', { top: 't', o: {} }), 't');
      t.is('in a partial', () => M.render('{{>p}}', { n: 5 }, { p: '[{{n ?? x}}{{m ?? y}}]' }), '[5y]');
      t.is('with other delimiters', () => r('<%a ?? b ?? t%>', { b: 'B' }, { tags: ['<%', '%>'] }), 'B');
      t.is('a section is not special', () => r('{{#a ?? b}}x{{/a ?? b}}', { a: 1 }), '');
      t.is('a filter in a name', () => r('{{ a | trim ?? x }}', { a: '  ' }), 'x');
      t.is('a filter that keeps the value', () => r('{{ a | trim ?? x }}', { a: ' y ' }), 'y');
      t.thrown('an empty name', () => r('{{ ?? x}}'), (e) => e.code === 'INVALID_TAG' && e.message === 'mustache: invalid ?? tag "?? x"');
      t.thrown('an empty name in the middle', () => r('{{a ?? ?? x}}'), (e) => e.code === 'INVALID_TAG');
      t.is('not rendered, no error', () => r('{{#no}}{{ ?? x}}{{/no}}ok'), 'ok');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

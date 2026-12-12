import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const r = (tpl, v = {}, cfg) => M.render(tpl, v, undefined, cfg);
      t.is('triple, value', () => r('{{{a ?? x}}}', { a: '<i>' }), '<i>');
      t.is('triple, text', () => r('{{{a ?? x y}}}'), 'x y');
      t.is('ampersand, value', () => r('{{& a ?? x}}', { a: '<i>' }), '<i>');
      t.is('ampersand, chain', () => r('{{&a ?? b ?? x}}', { b: '&' }), '&');
      t.is('the marker option', () => r('{{a ?: x}}', {}, { fallbackMarker: '?:' }), 'x');
      t.is('another marker, a value', () => r('{{a ?: b ?: x}}', { b: 'B' }, { fallbackMarker: '?:' }), 'B');
      t.is('the old marker is text then', () => r('{{a ?? x}}', { a: 1 }, { fallbackMarker: '?:' }), '');
      t.is('four characters', () => r('{{a !?!? x}}', {}, { fallbackMarker: '!?!?' }), 'x');
      for (const bad of ['?', '?????', 'ab', '', 5, null, '|?']) {
        t.thrown('invalid marker ' + JSON.stringify(bad), () => r('x', {}, { fallbackMarker: bad }), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: invalid fallbackMarker');
      }
      t.is('undefined marker is the default', () => r('{{a ?? x}}', {}, { fallbackMarker: undefined }), 'x');
      t.is('no config', () => r('{{a ?? x}}'), 'x');
      t.is('the array form of the config', () => M.render('<%a ?? x%>', {}, undefined, ['<%', '%>']), 'x');
      t.is('names without a marker are untouched', () => r('{{a}}{{{b}}}', { a: '<', b: '<' }), '&lt;<');
      t.eq('fallbacksOf', M.fallbacksOf('a {{x ?? y ?? z}}\n{{{p ?? q}}} {{#s}}{{n ??}}{{/s}} {{plain}}'), [
        { names: ['x', 'y'], text: 'z', line: 1, raw: false }, { names: ['p'], text: 'q', line: 2, raw: true }, { names: ['n'], text: '', line: 2, raw: false }]);
      t.eq('fallbacksOf with tags', M.fallbacksOf('<%a ?? b%>{{c ?? d}}', ['<%', '%>']), [{ names: ['a'], text: 'b', line: 1, raw: false }]);
      t.eq('fallbacksOf with a marker', M.fallbacksOf('{{a ?: b}}{{c ?? d}}', undefined, '?:'), [{ names: ['a'], text: 'b', line: 1, raw: false }]);
      t.eq('fallbacksOf: none', M.fallbacksOf('x{{a}}'), []);
      t.thrown('fallbacksOf: a template that does not parse', () => M.fallbacksOf('{{#a}}'), (e) => e.code === 'UNCLOSED_SECTION');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

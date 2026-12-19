import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.is('escape', () => M.json.escape('a"b'), 'a\\"b');
      t.is('escape with options', () => M.json.escape('é', { ascii: true }), '\\u00e9');
      t.thrown('escape checks the options', () => M.json.escape('x', { ascii: 'no' }), (e) => e.code === 'INVALID_OPTION');
      t.is('unescape', () => M.json.unescape('a\\u0041\\n\\"'), 'aA\n"');
      t.thrown('unescape of bad text', () => M.json.unescape('a"b'), (e) => e.code === 'INVALID_JSON_STRING' && e.message === 'mustache: invalid JSON string text');
      t.thrown('unescape of a lone backslash', () => M.json.unescape('a\\'), (e) => e.code === 'INVALID_JSON_STRING');
      t.is('jsonescape', () => M.render('{{{ v | jsonescape }}}', { v: 'a"/' }), 'a\\"/');
      t.is('jsonescape with flags', () => M.render('{{{ v | jsonescape ascii }}}', { v: 'é/' }), '\\u00e9\/');
      t.is('jsonquote', () => M.render('{{{ v | jsonquote }}}', { v: 'a"b' }), '"a\\"b"');
      t.is('jsonquote with html', () => M.render('{{{ v | jsonquote html }}}', { v: '<' }), '"\\u003c"');
      t.is('unknown words are ignored', () => M.render('{{{ v | jsonquote nothing }}}', { v: 'a' }), '"a"');
      t.is('output is escaped like any filter output', () => M.render('{{ v | jsonquote }}', { v: 'a' }), '&quot;a&quot;');
      t.is('missing value', () => M.render('[{{{ v | jsonquote }}}]', {}), '[]');
      t.ok('listed', ['jsonescape', 'jsonquote'].every((n) => M.registry.filterNames().includes(n)));
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

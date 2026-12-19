import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      M.registry.filters.args = (v, ...a) => JSON.stringify(a);
      const f = (tag, v = 1) => M.render('{{{ v | ' + tag + ' }}}', { v });
      t.is('words and quoted words', () => f('args "a b" c'), '["a b","c"]');
      t.is('a pipe inside quotes', () => f('args "x|y" | trim'), '["x|y"]');
      t.is('escaped quotes', () => f('args "say \\"hi\\""'), '["say \\"hi\\""]');
      t.is('an escaped backslash', () => f('args "a\\\\b"'), '["a\\\\b"]');
      t.is('an empty quoted word', () => f('args "" x ""'), '["","x",""]');
      t.is('quoted text inside a word', () => f('args ab"cd ef"gh'), '["abcd efgh"]');
      t.is('spaces between the words', () => f('args   a    "b  c"   d  '), '["a","b  c","d"]');
      t.is('no arguments', () => f('args'), '[]');
      t.is('two filters with quotes', () => f('args "1 2" | args'), '[]');
      t.thrown('an open quote', () => f('args "open'), (e) => e.message === 'mustache: unterminated quote in filter arguments');
      t.thrown('an open quote after an escape', () => f('args "a\\"'), (e) => e.message === 'mustache: unterminated quote in filter arguments');
      t.thrown('also for a missing value', () => M.render('{{ v | args "open }}', {}), (e) => e.message === 'mustache: unterminated quote in filter arguments');
      t.is('a quoted pipe in a section tag', () => M.render('{{#v | args "a|b"}}[{{{.}}}]{{/v | args "a|b"}}', { v: 1 }), '[["a|b"]]');
      delete M.registry.filters.args;
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

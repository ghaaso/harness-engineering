import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const r = M.registry;
      const calls = [];
      r.filters.nothing = () => { calls.push('nothing'); return undefined; };
      r.filters.nul = () => { calls.push('nul'); return null; };
      r.filters.mark = (v) => { calls.push('mark'); return v + '!'; };
      t.is('a filter that returns undefined ends the chain', () => M.render('[{{ v | nothing | mark }}]', { v: 1 }), '[]');
      t.eq('and the next one was not called', calls, ['nothing']);
      calls.length = 0;
      t.is('null too', () => M.render('[{{ v | nul | mark }}]', { v: 1 }), '[]');
      t.eq('not called either', calls, ['nul']);
      t.thrown('an unknown filter after the end of the chain is still an error', () => M.render('{{ v | nul | nope }}', { v: 1 }), (e) => e.message === 'mustache: unknown filter "nope"');
      r.filters.zero = () => 0;
      t.is('zero is shown', () => M.render('[{{ v | zero | mark }}]', { v: 1 }), '[0!]');
      t.is('an inverted section with filters', () => M.render('{{^v | nothing}}none{{/v | nothing}}', { v: 1 }), 'none');
      t.is('an inverted section with a value', () => M.render('{{^v | mark}}none{{/v | mark}}', { v: 1 }), '');
      r.filters.wrapin = (x) => [x, x + 1];
      t.is('a section over a list', () => M.render('{{#v | wrapin}}<{{.}}>{{/v | wrapin}}', { v: 1 }), '<1><2>');
      t.is('config.escape wins over the mode', () => M.render('{{x}}', { x: 'a' }, undefined, { mode: 'html', escape: (s) => '[' + s + ']' }), '[a]');
      t.thrown('but the mode is still checked', () => M.render('{{x}}', { x: 'a' }, undefined, { mode: 'nope', escape: (s) => s }), (e) => e.message === 'mustache: unknown mode "nope"');
      t.is('a config.escape that is not a function does not win', () => M.render('{{x}}', { x: '<' }, undefined, { mode: 'html', escape: 'no' }), '&lt;');
      t.is('whitespace and no spaces around the pipes', () => M.render('{{v|mark|mark}}{{  v  |  mark  }}', { v: 'a' }), 'a!!a!');
      for (const name of ['nothing', 'nul', 'mark', 'zero', 'wrapin']) delete r.filters[name];
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const r = M.registry;
      const msg = (fn) => { try { fn(); return 'no error'; } catch (e) { return e.message; } };
      t.ok('defineFilter returns the registry', r.defineFilter('twice', (v) => String(v) + String(v)) === r);
      t.is('and the filter works', () => M.render('{{ v | twice }}', { v: 'ab' }), 'abab');
      t.eq('already defined', msg(() => r.defineFilter('twice', (v) => v)), 'mustache: filter "twice" is already defined');
      t.ok('replace', r.defineFilter('twice', () => 'new', { replace: true }) === r && M.render('{{ v | twice }}', { v: 'ab' }) === 'new');
      t.eq('replace must be true', msg(() => r.defineFilter('twice', () => 'x', { replace: 1 })), 'mustache: filter "twice" is already defined');
      t.eq('a built-in is already defined', msg(() => r.defineFilter('trim', (v) => v)), 'mustache: filter "trim" is already defined');
      for (const bad of ['', 'a b', '1x', '-x', 'a.b', 5, null, undefined]) {
        t.eq('invalid name ' + String(bad), msg(() => r.defineFilter(bad, () => 1)), 'mustache: invalid filter name "' + bad + '"');
      }
      t.eq('names with a dash and digits are fine', msg(() => r.defineFilter('a-b_9', () => 1)), 'no error');
      t.eq('the function must be a function', msg(() => r.defineFilter('notfn', 'x')), 'mustache: filter "notfn" must be a function');
      t.eq('the name is checked before the function', msg(() => r.defineFilter('bad name', 'x')), 'mustache: invalid filter name "bad name"');
      t.eq('the function is checked before the duplicate', msg(() => r.defineFilter('twice', 5)), 'mustache: filter "twice" must be a function');
      t.ok('defineMode returns the registry', r.defineMode('shout', (s) => String(s).toUpperCase() + '!') === r);
      t.is('and the mode works', () => M.render('{{x}}|{{{x}}}', { x: 'a<' }, undefined, { mode: 'shout' }), 'A<!|a<');
      t.eq('mode already defined', msg(() => r.defineMode('shout', () => '')), 'mustache: mode "shout" is already defined');
      t.eq('the html mode is defined', msg(() => r.defineMode('html', () => '')), 'mustache: mode "html" is already defined');
      t.eq('mode replace', msg(() => r.defineMode('shout', () => 'z', { replace: true })), 'no error');
      t.eq('invalid mode name', msg(() => r.defineMode('a b', () => '')), 'mustache: invalid mode name "a b"');
      t.eq('the mode must be a function', msg(() => r.defineMode('m2', {})), 'mustache: mode "m2" must be a function');
      const names = r.filterNames();
      t.ok('filterNames is sorted and has the names', names.join() === [...names].sort().join() && ['a-b_9', 'trim', 'twice'].every((n) => names.includes(n)));
      t.ok('modeNames is sorted and has the names', r.modeNames().join() === [...r.modeNames()].sort().join() && ['html', 'shout'].every((n) => r.modeNames().includes(n)));
      t.eq('an object that was assigned directly is listed too', (r.filters.direct = (v) => v, r.filterNames().includes('direct')), true);
      for (const name of ['constructor', 'toString', 'hasOwnProperty', '__proto__', 'valueOf']) {
        t.eq('not a filter: ' + name, msg(() => M.render('{{ v | ' + name + ' }}', { v: 1 })), 'mustache: unknown filter "' + name + '"');
        t.eq('not a mode: ' + name, msg(() => M.render('x', {}, undefined, { mode: name })), 'mustache: unknown mode "' + name + '"');
      }
      for (const name of ['twice', 'a-b_9', 'direct']) delete r.filters[name];
      delete r.escapers.shout;
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

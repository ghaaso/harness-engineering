import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const f = (name, v) => M.render('{{{ v | ' + name + ' }}}', { v });
      t.is('swap', () => f('swap', 'Hello World 12'), 'hELLO wORLD 12');
      t.is('initials', () => f('initials', 'john ronald-reuel tolkien'), 'JRRT');
      t.is('initials of nothing', () => f('initials', ''), '');
      t.is('initials skip non-ASCII', () => f('initials', '\u00e9lan vital'), 'LV');
      t.is('ucfirst', () => f('ucfirst', 'hELLO'), 'HELLO');
      t.is('ucfirst of nothing', () => f('ucfirst', ''), '');
      t.is('lcfirst', () => f('lcfirst', 'Hello'), 'hello');
      t.is('lcfirst keeps the rest', () => f('lcfirst', 'ABC'), 'aBC');
      t.is('number', () => f('ucfirst', 12), '12');
      t.is('missing', () => M.render('[{{ n | swap }}]', {}), '[]');
      t.is('chain', () => f('title | snake', 'Hello big World'), 'hello_big_world');
      t.is('escaped after', () => M.render('{{ s | swap }}', { s: '<a>' }), '&lt;A&gt;');
      t.is('as a section', () => M.render('{{#s | lcfirst}}[{{.}}]{{/s | lcfirst}}', { s: 'ABC' }), '[aBC]');
      for (const name of ['title', 'camel', 'snake', 'kebab', 'constant', 'swap', 'initials', 'ucfirst', 'lcfirst', 'words', 'upper', 'lower', 'capitalize']) {
        t.ok('listed ' + name, M.registry.filterNames().includes(name));
      }
      const cases = [['hello', 'lower'], ['HELLO', 'upper'], ['helloWorld', 'camel'], ['helloWorld2', 'camel'], ['HelloWorld', 'pascal'], ['hello_world', 'snake'], ['hello-world', 'kebab'],
        ['HELLO_WORLD', 'constant'], ['Hello World', 'title'], ['Hello world', 'mixed'], ['Hello', 'mixed'], ['HTML', 'upper'], ['hello world', 'lower'], ['HELLO WORLD', 'upper'], ['a1', 'lower'], ['123', 'none'], ['', 'none'], ['helloW', 'mixed']];
      for (const [text, style] of cases) t.eq('caseOf ' + JSON.stringify(text), M.caseOf(text), style);
      t.eq('caseOf of a number', M.caseOf(42), 'none');
      t.is('the caseof filter', () => f('caseof', 'helloWorld'), 'camel');
      t.is('the filter of a number', () => f('caseof', 7), 'none');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

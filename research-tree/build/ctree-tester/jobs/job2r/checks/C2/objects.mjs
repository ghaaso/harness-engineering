import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const f = (tag, v) => M.render('{{{ v | ' + tag + ' }}}', { v });
      t.is('json with a width', () => f('json 2', { a: 1 }), '{\n  "a": 1\n}');
      t.is('json with width 10', () => f('json 10', [1]), '[\n          1\n]');
      t.is('keys', () => f('keys | join ,', { b: 1, a: 2 }), 'b,a');
      t.is('keys of a list', () => f('keys | join ,', ['x']), 'x');
      t.is('values', () => f('values | join ,', { a: 1, b: 2 }), '1,2');
      t.is('values of a string', () => f('values', 'x'), 'x');
      t.is('pick from a list of objects', () => f('pick n | join ,', [{ n: 1 }, { m: 2 }, { n: 3 }, 5, null]), '1,3');
      t.is('pick from an object', () => f('pick a', { a: 'A' }), 'A');
      t.is('pick a missing key', () => M.render('[{{{ v | pick z }}}]', { v: { a: 1 } }), '[]');
      t.is('pick only own keys', () => M.render('[{{{ v | pick toString }}}]', { v: { a: 1 } }), '[]');
      t.is('get', () => f('get a.b', { a: { b: 'x' } }), 'x');
      t.is('get through a list', () => f('get a.1.b', { a: [{ b: 1 }, { b: 2 }] }), '2');
      t.is('get a missing path', () => M.render('[{{{ v | get a.z.y }}}]', { v: { a: {} } }), '[]');
      t.is('get only own keys', () => M.render('[{{{ v | get toString }}}]', { v: { a: 1 } }), '[]');
      t.is('get without a path', () => f('get', { a: 1 }).length > 0, true);
      t.is('sum', () => f('sum', [1, 2, 3.5]), '6.5');
      t.is('sum of numeric strings, others ignored', () => f('sum', [1, '2', 'x', null, true, '']), '3');
      t.is('sum of nothing', () => f('sum', []), '0');
      t.is('min', () => f('min', [3, '1', 2]), '1');
      t.is('max', () => f('max', [3, '10', 2]), '10');
      t.is('min of nothing', () => M.render('[{{{ v | min }}}]', { v: [] }), '[]');
      t.is('max of words', () => M.render('[{{{ v | max }}}]', { v: ['a', 'b'] }), '[]');
      t.is('sum of a number', () => f('sum', 7), '7');
      t.is('chain', () => f('pick n | sum', [{ n: 1 }, { n: 2 }]), '3');
      for (const name of ['join', 'json', 'first', 'last', 'length', 'sort', 'uniq', 'flip', 'keys', 'values', 'pick', 'sum', 'min', 'max', 'get']) {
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

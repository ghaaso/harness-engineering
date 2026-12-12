import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const f = (tag, v) => M.render('{{{ v | ' + tag + ' }}}', { v });
      t.is('first of a list', () => f('first', [3, 1]), '3');
      t.is('first of a string', () => f('first', 'abc'), 'a');
      t.is('first N of a list', () => f('first 2 | join ,', [1, 2, 3]), '1,2');
      t.is('first N of a string', () => f('first 2', 'abc'), 'ab');
      t.is('first of an empty list', () => M.render('[{{{ v | first }}}]', { v: [] }), '[]');
      t.is('first of a number', () => f('first', 42), '42');
      t.is('last of a list', () => f('last', [3, 1]), '1');
      t.is('last of a string', () => f('last', 'abc'), 'c');
      t.is('last N', () => f('last 2 | join ,', [1, 2, 3]), '2,3');
      t.is('last N of a string', () => f('last 2', 'abc'), 'bc');
      t.is('last 0', () => f('last 0 | length', [1, 2]), '0');
      t.is('length of a list', () => f('length', [1, 2, 3]), '3');
      t.is('length of a string', () => f('length', 'abcd'), '4');
      t.is('length of an object', () => f('length', { a: 1, b: 2 }), '2');
      t.is('length of a number', () => f('length', 12345), '5');
      t.is('sort numbers', () => f('sort | join ,', [10, 9, 100]), '9,10,100');
      t.is('sort strings', () => f('sort | join ,', ['b', 'C', 'a']), 'C,a,b');
      t.is('sort mixed: as strings', () => f('sort | join ,', [10, 9, 'x']), '10,9,x');
      t.is('sort desc', () => f('sort desc | join ,', [1, 3, 2]), '3,2,1');
      t.is('sort by a key', () => f('sort by n | pick n | join ,', [{ n: 3 }, { n: 1 }, { n: 2 }]), '1,2,3');
      t.is('sort by a key, items without it last', () => f('sort by n | pick id | join ,', [{ id: 'x' }, { n: 2, id: 'b' }, { n: 1, id: 'a' }]), 'a,b,x');
      t.is('sort by a key, desc', () => f('sort desc by n | pick n | join ,', [{ n: 1 }, { n: 3 }, { n: 2 }]), '3,2,1');
      t.is('sort keeps the original', () => { const a = [2, 1]; f('sort', a); return a; }, [2, 1]);
      t.is('sort of a string', () => f('sort', 'ba'), 'ba');
      t.is('uniq', () => f('uniq | join ,', [1, 2, 1, 3, 2]), '1,2,3');
      t.is('uniq is strict', () => f('uniq | length', [1, '1', 1]), '2');
      t.is('flip', () => f('flip | join ,', [1, 2, 3]), '3,2,1');
      t.is('flip keeps the original', () => { const a = [1, 2]; f('flip', a); return a; }, [1, 2]);
      t.is('flip of a string', () => f('flip', 'ab'), 'ab');
      t.is('a filtered list feeds a section', () => M.render('{{#l | sort desc}}{{.}}{{/l | sort desc}}', { l: [1, 3, 2] }), '321');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

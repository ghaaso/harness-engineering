import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const f = (tag, v) => M.render('{{{ v | ' + tag + ' }}}', { v });
      t.is('padstart with a character', () => f('padstart 5 0', 7), '00007');
      t.is('padstart with spaces', () => f('padstart 5', 'ab'), '   ab');
      t.is('padstart with a longer filler, cut', () => f('padstart 7 "xy"', 'ab'), 'xyxyxab');
      t.is('padstart, already long enough', () => f('padstart 2 0', 'abc'), 'abc');
      t.is('padstart, empty filler', () => f('padstart 5 ""', 'ab'), 'ab');
      t.is('padend', () => f('padend 4 "ab"', 'x'), 'xaba');
      t.is('padend with spaces', () => f('padend 4', 'x'), 'x   ');
      for (const bad of ['x', '-1', '1.5', '']) t.is('invalid width ' + JSON.stringify(bad), () => f('padstart ' + (bad === '' ? '""' : bad) + ' 0', 'ab'), 'ab');
      t.is('no width', () => f('padend', 'ab'), 'ab');
      t.is('center, even', () => f('center 6 "*"', 'ab'), '**ab**');
      t.is('center, odd: the extra one on the right', () => f('center 5 "*"', 'ab'), '*ab**');
      t.is('center with spaces', () => f('center 5', 'ab'), ' ab  ');
      t.is('center, no room', () => f('center 2 "*"', 'abc'), 'abc');
      t.is('repeat', () => f('repeat 3', 'ab'), 'ababab');
      t.is('repeat zero', () => f('repeat 0', 'ab'), '');
      t.is('repeat limit', () => f('repeat 100', 'a').length, 100);
      t.is('repeat over the limit', () => f('repeat 101', 'ab'), 'ab');
      t.is('repeat, not a number', () => f('repeat x', 'ab'), 'ab');
      t.is('indent', () => f('indent 2', 'a\n\nb'), '  a\n\n  b');
      t.is('indent zero', () => f('indent 0', 'a'), 'a');
      t.is('indent, bad width', () => f('indent -1', 'a'), 'a');
      t.is('number', () => f('padstart 3 0', 5), '005');
      t.is('missing', () => M.render('[{{{ v | padstart 3 }}}]', {}), '[]');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

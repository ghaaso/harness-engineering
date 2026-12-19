import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const { MustacheError } = M;
      const code = (fn) => { try { fn(); return 'no error'; } catch (e) { return [e.code, e.message, e instanceof MustacheError]; } };
      for (const ok of ['A', 'A1', 'A_B2', 'UNKNOWN_FILTER', 'X9_Y_Z']) t.eq('valid code ' + ok, code(() => new MustacheError(ok, 'd')), 'no error');
      for (const bad of ['', 'a', 'A b', 'A__B', 'A_', '_A', '1A', 'aB', 5, null, undefined]) {
        t.eq('invalid code ' + JSON.stringify(bad), code(() => new MustacheError(bad, 'd')), ['INVALID_ERROR_CODE', 'mustache: invalid error code "' + String(bad) + '"', true]);
      }
      const plain = new MustacheError('A', 'd');
      t.ok('line, column and cause are absent unless given', !('line' in plain) && !('column' in plain) && plain.cause === undefined);
      const cause = new Error('inner');
      const e = new MustacheError('B', 'd', { cause, line: 3, column: 9 });
      t.eq('options', [e.cause === cause, e.line, e.column], [true, 3, 9]);
      t.eq('a line alone', [new MustacheError('B', 'd', { line: 1 }).line, 'column' in new MustacheError('B', 'd', { line: 1 })], [1, false]);
      const rest = (o) => { const { name, ...others } = o; return others; };
      t.eq('toJSON without a position', rest(plain.toJSON()), { code: 'A', message: 'mustache: d' });
      t.eq('toJSON with a position', rest(e.toJSON()), { code: 'B', message: 'mustache: d', line: 3, column: 9 });
      t.eq('JSON.stringify uses it', rest(JSON.parse(JSON.stringify(e))), { code: 'B', message: 'mustache: d', line: 3, column: 9 });
      t.ok('toString', /^[A-Za-z]+ \[B\]: mustache: d$/.test(String(e)) && String(e).endsWith('[B]: mustache: d'));
      t.ok('is', MustacheError.is(e) && !MustacheError.is(new Error('x')) && !MustacheError.is({ code: 'A' }) && !MustacheError.is(null) && !MustacheError.is(undefined));
      class Sub extends MustacheError {}
      t.ok('is, for a subclass', MustacheError.is(new Sub('C', 'd')));
      t.ok('stack', typeof plain.stack === 'string' && plain.stack.includes('mustache: d'));
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

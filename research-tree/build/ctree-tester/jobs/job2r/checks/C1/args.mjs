import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const r = (tpl, v = {}, cfg) => M.render(tpl, v, undefined, cfg);
      const err = (tpl, v, cfg) => { try { r(tpl, v, cfg); return 'no error'; } catch (e) { return [e.code, e.message]; } };
      t.is('a count from a name', () => r('{{#repeat n}}x{{/repeat}}', { n: 3 }), 'xxx');
      t.is('a dotted name', () => r('{{#repeat a.n}}x{{/repeat}}', { a: { n: 2 } }), 'xx');
      t.is('a name found in a parent context', () => r('{{#o}}{{#repeat n}}x{{/repeat}}{{/o}}', { n: 2, o: {} }), 'xx');
      t.is('spaces in the tag', () => r('{{#  repeat   2   }}x{{/ repeat }}'), 'xx');
      t.is('index and number', () => r('{{#repeat 3}}{{@index}}{{@number}} {{/repeat}}'), '01 12 23 ');
      t.is('count', () => r('{{#repeat 2}}{{@count}}{{/repeat}}'), '22');
      t.is('first and last as sections', () => r('{{#repeat 3}}{{#@first}}F{{/@first}}{{#@last}}L{{/@last}}.{{/repeat}}'), 'F..L.');
      t.is('first and last, one time', () => r('{{#repeat 1}}{{#@first}}F{{/@first}}{{#@last}}L{{/@last}}{{/repeat}}'), 'FL');
      t.is('inverted loop variables', () => r('{{#repeat 2}}{{^@last}}a{{/@last}}{{#@last}}b{{/@last}}{{/repeat}}'), 'ab');
      t.is('outer values stay visible', () => r('{{#repeat 2}}{{x}}{{@index}}{{/repeat}}', { x: 'v' }), 'v0v1');
      t.is('inside a list', () => r('{{#l}}{{#repeat 2}}{{.}}{{/repeat}}{{/l}}', { l: ['a', 'b'] }), 'aabb');
      t.is('a separator', () => r('{{#repeat 3 sep=", "}}{{@number}}{{/repeat}}'), '1, 2, 3');
      t.is('an empty separator', () => r('{{#repeat 2 sep=""}}x{{/repeat}}'), 'xx');
      t.is('a separator with a count from a name', () => r('{{#repeat n sep="-"}}x{{/repeat}}', { n: 2 }), 'x-x');
      t.is('no separator for one', () => r('{{#repeat 1 sep=", "}}x{{/repeat}}'), 'x');
      t.is('a repeat of the loop variables is escaped like any value', () => r('{{#repeat 1}}{{@first}}{{/repeat}}'), 'true');
      t.eq('a negative count', err('{{#repeat n}}x{{/repeat}}', { n: -1 }), ['INVALID_REPEAT', 'mustache: invalid repeat count "n"']);
      t.eq('a count that is not a number', err('{{#repeat n}}x{{/repeat}}', { n: '2' }), ['INVALID_REPEAT', 'mustache: invalid repeat count "n"']);
      t.eq('a missing count', err('{{#repeat n}}x{{/repeat}}', {}), ['INVALID_REPEAT', 'mustache: invalid repeat count "n"']);
      t.eq('a fraction', err('{{#repeat n}}x{{/repeat}}', { n: 1.5 }), ['INVALID_REPEAT', 'mustache: invalid repeat count "n"']);
      t.eq('a tag that does not fit', err('{{#repeat 2 by=3}}x{{/repeat}}'), ['INVALID_REPEAT', 'mustache: invalid repeat tag "2 by=3"']);
      t.is('a plain section called repeat is not special', () => r('{{#repeat}}x{{/repeat}}', { repeat: true }), 'x');
      t.is('remaining', () => r('{{#repeat 3}}{{@remaining}}{{/repeat}}'), '210');
      t.is('odd and even', () => r('{{#repeat 4}}{{#@odd}}o{{/@odd}}{{#@even}}e{{/@even}}{{/repeat}}'), 'oeoe');
      t.is('middle', () => r('{{#repeat 4}}{{#@middle}}m{{/@middle}}{{^@middle}}-{{/@middle}}{{/repeat}}'), '-mm-');
      t.is('one round has them all', () => r('{{#repeat 1}}{{@first}} {{@last}} {{@middle}} {{@odd}} {{@even}} {{@remaining}}{{/repeat}}'), 'true true false true false 0');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

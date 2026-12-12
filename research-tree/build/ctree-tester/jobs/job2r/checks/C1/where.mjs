import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const r = (tpl, v = {}, cfg, partials) => M.render(tpl, v, partials, cfg);
      const err = (tpl, v, cfg) => { try { r(tpl, v, cfg); return 'no error'; } catch (e) { return [e.code, e.message]; } };
      t.is('in a partial', () => r('{{>p}}', {}, undefined, { p: '{{#repeat 2}}p{{@index}}{{/repeat}}' }), 'p0p1');
      t.is('in a partial from a function', () => r('{{>p}}', {}, undefined, () => '{{#repeat 2}}q{{/repeat}}'), 'qq');
      t.is('a partial inside the body', () => r('{{#repeat 2}}{{>p}}{{/repeat}}', {}, undefined, { p: '[{{@number}}]' }), '[1][2]');
      t.is('other delimiters', () => r('<%#repeat 2%>x<%/repeat%>', {}, { tags: ['<%', '%>'] }), 'xx');
      t.is('the ordinary tags are text with other delimiters', () => r('{{#repeat 2}}x{{/repeat}}', {}, { tags: ['<%', '%>'] }), '{{#repeat 2}}x{{/repeat}}');
      t.is('the array form of the config', () => r('<%#repeat 2%>x<%/repeat%>', {}, ['<%', '%>']), 'xx');
      t.eq('a nested repeat', err('{{#repeat 1}}{{#repeat 1}}x{{/repeat}}{{/repeat}}'), ['NESTED_REPEAT', 'mustache: repeat sections cannot nest']);
      t.eq('a nested repeat in a partial', err('{{>p}}', {}, undefined), 'no error');
      t.thrown('nested in a partial', () => r('{{>p}}', {}, undefined, { p: '{{#repeat 1}}{{#repeat 1}}x{{/repeat}}{{/repeat}}' }), (e) => e.code === 'NESTED_REPEAT');
      t.eq('the default limit', err('{{#repeat 1000}}{{/repeat}}'), 'no error');
      t.eq('over the default limit', err('{{#repeat 1001}}x{{/repeat}}'), ['REPEAT_LIMIT', 'mustache: repeat count 1001 is over the limit 1000']);
      t.eq('over the limit by a name', err('{{#repeat n}}x{{/repeat}}', { n: 5000 }), ['REPEAT_LIMIT', 'mustache: repeat count 5000 is over the limit 1000']);
      t.eq('maxRepeat', err('{{#repeat 4}}x{{/repeat}}', {}, { maxRepeat: 3 }), ['REPEAT_LIMIT', 'mustache: repeat count 4 is over the limit 3']);
      t.eq('maxRepeat can be raised', err('{{#repeat 1500}}{{/repeat}}', {}, { maxRepeat: 2000 }), 'no error');
      t.is('exactly maxRepeat', () => r('{{#repeat 3}}x{{/repeat}}', {}, { maxRepeat: 3 }), 'xxx');
      for (const bad of [0, -1, 1.5, '3', null, Infinity]) {
        t.eq('invalid maxRepeat ' + String(bad), err('x', {}, { maxRepeat: bad }), ['INVALID_OPTION', 'mustache: maxRepeat must be a whole number of at least 1']);
      }
      t.is('undefined maxRepeat is the default', () => r('{{#repeat 2}}x{{/repeat}}', {}, { maxRepeat: undefined }), 'xx');
      t.thrown('an unclosed repeat is a parse error', () => r('{{#repeat 2}}x'), (e) => e.code === 'UNCLOSED_SECTION');
      t.is('a lone closing tag stays as the parser sees it', () => { try { r('x{{/repeat}}'); return 'no error'; } catch (e) { return e.code; } }, 'UNOPENED_SECTION');
      t.is('Mustache.parse understands the tag', () => M.parse('{{#repeat 2}}x{{/repeat}}', ['{{', '}}']).length, 1);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

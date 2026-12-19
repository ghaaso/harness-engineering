import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const k = M.compile;
      const wipe = () => { for (const e of k.keys()) k.drop(e.template, e.config); };
      k.setLimit(100);
      wipe();
      k.stats(true);
      const a = k('<%x%>', ['<%', '%>']);
      t.is('renders with the tags', () => a({ x: '<' }), '&lt;');
      t.ok('same arguments, same function', k('<%x%>', ['<%', '%>']) === a);
      t.ok('no config is another entry', k('<%x%>') !== a);
      t.ok('the object form is another entry', k('<%x%>', { tags: ['<%', '%>'] }) !== a);
      t.ok('key order matters', k('t', { mode: 'html', tags: ['{{', '}}'] }) !== k('t', { tags: ['{{', '}}'], mode: 'html' }));
      t.eq('template and config on the function', [a.template, a.config], ['<%x%>', ['<%', '%>']]);
      t.is('mode in the config', () => k('{{x}}', { mode: 'url' })({ x: 'a b' }), 'a%20b');
      t.is('partials', () => k('{{>p}}')({}, { p: 'P' }), 'P');
      wipe();
      k.stats(true);
      const escape = (s) => '[' + s + ']';
      const f1 = k('{{x}}', { escape });
      const f2 = k('{{x}}', { escape });
      t.ok('a config with a function is not remembered', f1 !== f2 && k.size() === 0);
      t.is('and works', () => f1({ x: 1 }), '[1]');
      t.is('with the custom escape', () => k('{{x}}', { escape })({ x: 'a' }), '[a]');
      t.eq('both counted as misses', k.stats(), { hits: 0, misses: 3, evictions: 0, size: 0 });
      t.thrown('a template that does not parse', () => k('{{#a}}'), (e) => e.code === 'UNCLOSED_SECTION');
      t.thrown('also with the tags of the config', () => k('<%#a%>', ['<%', '%>']), (e) => e.code === 'UNCLOSED_SECTION');
      t.eq('nothing stored or counted for it', k.stats(), { hits: 0, misses: 3, evictions: 0, size: 0 });
      wipe();
      const x = k('x'); k('y'); k('z', ['{{', '}}']);
      k('x');
      t.eq('order after using the first again', k.keys(), [{ template: 'y', config: undefined }, { template: 'z', config: ['{{', '}}'] }, { template: 'x', config: undefined }]);
      wipe();
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

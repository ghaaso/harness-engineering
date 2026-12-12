import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const q = (v, shellOptions) => M.render('{{v}}', { v }, undefined, { mode: 'shell', shellOptions });
      t.is('double quotes', () => q('a b', { style: 'double' }), '"a b"');
      t.is('double: the special characters', () => q('a"b$c`d\\e', { style: 'double' }), '"a\\"b\\$c\\`d\\\\e"');
      t.is('double: the empty string', () => q('', { style: 'double' }), '""');
      t.is('double: a single quote needs nothing', () => q("it's", { style: 'double' }), '"it\'s"');
      t.is('ansi', () => q('a b', { style: 'ansi' }), "$'a b'");
      t.is('ansi: named escapes', () => q("a\\b'c\nd\re\tf", { style: 'ansi' }), "$'a\\\\b\\'c\\nd\\re\\tf'");
      t.is('ansi: other control characters', () => q('\u0001\u001f\u007f', { style: 'ansi' }), "$'\\x01\\x1f\\x7f'");
      t.is('ansi: the empty string', () => q('', { style: 'ansi' }), "$''");
      t.is('ansi: other characters stay', () => q('café "$', { style: 'ansi' }), "$'café \"$'");
      t.is('single is the default style', () => q('a b', { style: 'single' }), "'a b'");
      t.is('safe words stay bare', () => q('a_B-9/x.y:z,@%+=', { safe: true }), 'a_B-9/x.y:z,@%+=');
      t.is('a word with a space is quoted', () => q('a b', { safe: true }), "'a b'");
      t.is('the empty string is quoted', () => q('', { safe: true }), "''");
      t.is('a word with a dollar is quoted', () => q('a$b', { safe: true }), "'a$b'");
      t.is('safe with double', () => q('a b', { safe: true, style: 'double' }), '"a b"');
      t.is('safe with ansi, bare', () => q('abc', { safe: true, style: 'ansi' }), 'abc');
      t.is('safe false is quoting all', () => q('abc', { safe: false }), "'abc'");
      t.is('numbers', () => q(12, { safe: true }), '12');
      t.is('triple tags stay raw', () => M.render('{{{v}}}', { v: "it's" }, undefined, { mode: 'shell', shellOptions: { style: 'double' } }), "it's");
      t.is('with other delimiters', () => M.render('<%v%>', { v: 'a b' }, undefined, { mode: 'shell', tags: ['<%', '%>'], shellOptions: { style: 'double' } }), '"a b"');
      const values = ['plain', 'a b', '$(touch /tmp/pwned2)', '`id`', "it's", 'a;b', '*', 'new\nline', '-n', '\\', '"dq"', '~', '$HOME', 'tab\there', 'x\\ny', '!history', 'café'];
      for (const style of ['double', 'ansi']) {
        for (const v of values) {
          const cmd = M.render('printf %s {{v}}', { v }, undefined, { mode: 'shell', shellOptions: { style } });
          const r = h.spawn('bash', [], { input: cmd + '\n' });
          t.eq(style + ' word ' + JSON.stringify(v), r.stdout, v);
        }
      }
      t.ok('nothing executed', !h.fs.existsSync('/tmp/pwned2'));
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

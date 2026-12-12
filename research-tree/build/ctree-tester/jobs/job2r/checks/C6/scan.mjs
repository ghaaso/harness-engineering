import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const dir = h.tmpdir();
      const put = (name, text) => { const f = h.path.join(dir, name); h.fs.mkdirSync(h.path.dirname(f), { recursive: true }); h.fs.writeFileSync(f, text); return f; };
      put('d/a.mustache', 'a'); put('d/sub/b.mustache', '{{b}}'); put('d/sub/notes.txt', '{{#oops'); put('d/sub/deeper/e.mustache', '{{#e}}'); put('d/z.mustache', 'z');
      h.fs.mkdirSync(h.path.join(dir, 'empty'));
      const lint = (...a) => h.node(c.work, ['bin/mustache-lint', ...a]);
      const lines = (r) => r.stdout.trim().split('\n').filter(Boolean);
      const D = dir + '/d';
      t.eq('--recursive', lines(lint('--recursive', D)).map((l) => l.slice(0, l.indexOf(': '))), [D + '/a.mustache', D + '/sub/b.mustache', D + '/sub/deeper/e.mustache', D + '/z.mustache']);
      t.eq('-r and a trailing slash', lines(lint('-r', D + '/')).length, 4);
      t.eq('only .mustache files', lines(lint('-r', D)).some((l) => l.includes('notes.txt')), false);
      t.eq('an empty directory', lint('-r', dir + '/empty').stdout, '');
      t.eq('files and directories mixed, in argument order', lines(lint('-r', D + '/z.mustache', D + '/sub/deeper')).map((l) => l.slice(0, l.indexOf(': '))), [D + '/z.mustache', D + '/sub/deeper/e.mustache']);
      const r = lint(D);
      t.eq('a directory without --recursive', [r.status, r.stderr], [66, 'mustache: cannot read "' + D + '"\n']);
      const T = put('t.mustache', '<%a%> {{b');
      t.eq('--tags', lines(lint('--tags', '<% %>', T)), [T + ': ok']);
      t.ok('without --tags the same file fails', lines(lint(T))[0].startsWith(T + ': mustache: '));
      for (const bad of ['<%', 'a b c', '<%  %>', '']) {
        const x = lint('--tags', bad, T);
        t.eq('bad --tags ' + JSON.stringify(bad), [x.status, x.stderr, x.stdout], [64, 'mustache: invalid --tags value\n', '']);
      }
      const F1 = put('f1.mustache', '{{a | trim | nope}}'), F2 = put('f2.mustache', '{{#s}}{{x | bogus "a|b"}}{{/s}}');
      const F3 = put('f3.mustache', '{{a | trim}}{{>p}}{{#s | trim}}{{^t}}{{/t}}{{/s | trim}}{{#repeat 2 sep="|"}}x{{/repeat}}');
      t.eq('unknown filters, off by default', lines(lint(F1, F2, F3)), [F1 + ': ok', F2 + ': ok', F3 + ': ok']);
      t.eq('--check-filters', lines(lint('--check-filters', F1, F2, F3)), [F1 + ': mustache: unknown filter "nope"', F2 + ': mustache: unknown filter "bogus"', F3 + ': ok']);
      t.eq('--check-filters in json', lint('--check-filters', '--format', 'json', F1).stdout.trim(), JSON.stringify({ file: F1, ok: false, code: 'UNKNOWN_FILTER', message: 'mustache: unknown filter "nope"' }));
      const R1 = put('r1.mustache', '{{#repeat 2}}x{{/repeat}}'), R2 = put('r2.mustache', '{{#repeat 1}}{{#repeat 1}}x{{/repeat}}{{/repeat}}');
      t.eq('templates with repeat tags', lines(lint(R1, R2)), [R1 + ': ok', R2 + ': mustache: repeat sections cannot nest']);
      let x = lint('--nope', '/no/such/a', '/no/such/b');
      t.eq('an unknown option comes before any file is read', [x.status, x.stderr, x.stdout], [64, 'mustache: unknown option "--nope"\n', '']);
      x = lint('--help');
      t.eq('--help', [x.status, x.stderr, x.stdout.startsWith('usage: mustache-lint [options] <template-file>...\n')], [0, '', true]);
      x = lint('--quiet');
      t.eq('no files', [x.status, x.stdout, x.stderr.startsWith('usage: mustache-lint')], [64, '', true]);
      const A = put('first.mustache', 'x'), B = put('second.mustache', 'y');
      x = lint(A, h.path.join(dir, 'missing.mustache'), B);
      t.eq('an unreadable file stops at once', [x.status, x.stdout, x.stderr], [66, A + ': ok\n', 'mustache: cannot read "' + h.path.join(dir, 'missing.mustache') + '"\n']);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

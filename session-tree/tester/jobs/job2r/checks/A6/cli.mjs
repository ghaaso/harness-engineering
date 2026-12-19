import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const dir = h.tmpdir();
      const T = h.path.join(dir, 't.mustache'), D = h.path.join(dir, 'd.json');
      h.fs.writeFileSync(D, '{}');
      const run = (tpl, args) => { h.fs.writeFileSync(T, tpl); const r = h.node(c.work, ['bin/mustache-json', ...args, T, D]); return { ...r, stdout: r.stdout.replace(/\n$/, '') }; };
      let r = h.node(c.work, ['bin/mustache-json', '--help']);
      t.eq('--help status', [r.status, r.stderr], [0, '']);
      t.ok('--help first line', r.stdout.startsWith('usage: mustache-json [options] <template-file> <data.json>\n'));
      r = h.node(c.work, ['bin/mustache-json', '--version']);
      t.eq('--version', [r.status, r.stdout], [0, 'mustache-json 4.2.0\n']);
      r = h.node(c.work, ['bin/mustache-json', '--nope', '/no/such/a', '/no/such/b']);
      t.eq('unknown option comes before any file is read', [r.status, r.stderr, r.stdout], [64, 'mustache: unknown option "--nope"\n', '']);
      r = h.node(c.work, ['bin/mustache-json', T, D, '--mode']);
      t.eq('missing value', [r.status, r.stderr], [64, 'mustache: option "--mode" needs a value\n']);
      r = h.node(c.work, ['bin/mustache-json', T]);
      t.eq('one file', r.status, 64);
      t.ok('one file: usage line', /^usage/.test(r.stderr));
      r = run('{{a}}', ['--strict']);
      t.eq('--strict', [r.status, r.stdout, r.stderr], [1, '', 'mustache: undefined variable "a"\n']);
      r = run('{{#a}}{{/a}}', ['--strict']);
      t.eq('--strict leaves sections alone', [r.status, r.stdout], [0, '']);
      r = run('{{#a}}{{/a}}', ['--strict-all']);
      t.eq('--strict-all sections', [r.status, r.stderr], [1, 'mustache: undefined section "a"\n']);
      r = run('{{>p}}', ['--strict-all']);
      t.eq('--strict-all partials', [r.status, r.stderr], [1, 'mustache: missing partial "p"\n']);
      r = run('x\n  {{a}}', ['--strict', '--json-errors']);
      t.eq('--json-errors', JSON.parse(r.stderr.trim()), { code: 'UNDEFINED_VARIABLE', message: 'mustache: undefined variable "a"', line: 2, column: 3 });
      t.eq('--json-errors is one line', r.stderr.trim().split('\n').length, 1);
      r = run('a', ['--mode', 'x', '--json-errors']);
      t.eq('--json-errors without a position', JSON.parse(r.stderr.trim()), { code: 'UNKNOWN_MODE', message: 'mustache: unknown mode "x"' });
      t.eq('comments are plain by default', run('a\n{{!-- c --}}\nb', []).stdout, 'a\n\nb');
      t.eq('--standalone-comments', run('a\n{{!-- c --}}\nb', ['--standalone-comments']).stdout, 'a\nb');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

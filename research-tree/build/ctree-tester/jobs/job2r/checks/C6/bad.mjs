import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const dir = h.tmpdir();
      const OK = h.path.join(dir, 'ok.mustache'), BAD = h.path.join(dir, 'bad.mustache');
      h.fs.writeFileSync(OK, '{{#a}}x{{/a}}');
      h.fs.writeFileSync(BAD, 'text {{#a}}x');
      let r = h.node(c.work, ['bin/mustache-lint', BAD]);
      t.eq('invalid status', r.status, 1);
      t.ok('invalid line', r.stdout.startsWith(BAD + ': ') && /Unclosed section/.test(r.stdout));
      r = h.node(c.work, ['bin/mustache-lint', BAD, OK]);
      t.eq('mixed status', r.status, 1);
      const lines = r.stdout.trim().split('\n');
      t.ok('both reported in argument order', lines.length === 2 && lines[0].startsWith(BAD + ': ') && lines[1] === OK + ': ok');
      r = h.node(c.work, ['bin/mustache-lint', h.path.join(dir, 'gone.mustache')]);
      t.eq('unreadable status', r.status, 66);
      t.ok('unreadable message', r.stderr.startsWith('mustache: cannot read "'));
      r = h.node(c.work, ['bin/mustache-lint']);
      t.eq('no files status', r.status, 64);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

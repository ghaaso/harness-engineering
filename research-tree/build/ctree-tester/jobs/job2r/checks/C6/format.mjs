import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const dir = h.tmpdir();
      const put = (name, text) => { const f = h.path.join(dir, name); h.fs.writeFileSync(f, text); return f; };
      const OK = put('ok.mustache', '{{a}} {{{b}}} {{#l}}{{x}}{{/l}}');
      const NONE = put('none.mustache', 'plain text');
      const BAD = put('bad.mustache', 'a\n{{#b}}');
      let expected;
      try { M.parse('a\n{{#b}}'); } catch (e) { expected = { code: e.code, message: e.message, line: e.line, column: e.column }; }
      const lint = (...a) => h.node(c.work, ['bin/mustache-lint', ...a]);
      const lines = (r) => r.stdout.trim().split('\n').filter(Boolean);
      const json = (...a) => lines(lint('--format', 'json', ...a)).map((l) => JSON.parse(l));
      t.eq('json, a template that parses', json(OK), [{ file: OK, ok: true }]);
      t.eq('json, a template that does not', json(BAD), [{ file: BAD, ok: false, ...expected }]);
      t.eq('json, in argument order', json(BAD, OK).map((x) => x.file), [BAD, OK]);
      t.eq('json with the variables', json('--vars', OK), [{ file: OK, ok: true, vars: ['a', 'b'] }]);
      t.eq('json with no variables', json('--vars', NONE), [{ file: NONE, ok: true, vars: [] }]);
      t.eq('json: --quiet drops the ok objects only', json('--quiet', OK, BAD).map((x) => x.file), [BAD]);
      t.eq('text with the variables', lines(lint('--vars', OK, NONE)), [OK + ': ok', OK + ': vars a, b', NONE + ': ok', NONE + ': vars (none)']);
      t.eq('text: a failing template has no vars line', lines(lint('--vars', BAD)), [BAD + ': ' + expected.message]);
      t.eq('text summary', lines(lint('--summary', OK, BAD, NONE)).slice(-1), ['3 files, 1 failed']);
      t.eq('summary with all fine', lines(lint('--summary', OK)), [OK + ': ok', '1 files, 0 failed']);
      t.eq('json summary', json('--summary', OK, BAD).slice(-1), [{ summary: { files: 2, failed: 1 } }]);
      t.eq('json summary, even with --quiet', json('--quiet', '--summary', OK), [{ summary: { files: 1, failed: 0 } }]);
      let r = h.node(c.work, ['bin/mustache-lint', '-'], { input: '{{a}}' });
      t.eq('standard input', r.stdout, '<stdin>: ok\n');
      r = h.node(c.work, ['bin/mustache-lint', '--format', 'json', '-', OK], { input: '{{#a}}' });
      t.eq('standard input, failing, and a file', r.stdout.trim().split('\n').map((l) => JSON.parse(l)).map((x) => [x.file, x.ok, x.code]), [['<stdin>', false, 'UNCLOSED_SECTION'], [OK, true, undefined]]);
      r = lint('--format', 'xml', OK);
      t.eq('a format that does not exist', [r.status, r.stderr, r.stdout], [64, 'mustache: invalid --format value "xml"\n', '']);
      r = lint(OK, '--format');
      t.eq('a format without a value', [r.status, r.stderr], [64, 'mustache: option "--format" needs a value\n']);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

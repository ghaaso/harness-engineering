import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const at = (tpl, v = {}, p, strict = true) => { try { M.render(tpl, v, p, { strict }); return 'no error'; } catch (e) { return [e.code, e.line, e.column]; } };
      t.eq('line and column', at('ab\n  {{x}}'), ['UNDEFINED_VARIABLE', 2, 3]);
      t.eq('first line', at('{{x}}'), ['UNDEFINED_VARIABLE', 1, 1]);
      t.eq('inside a section', at('{{#l}}\n{{y}}{{/l}}', { l: [{}] }), ['UNDEFINED_VARIABLE', 2, 1]);
      t.eq('inside a partial: position in the partial', at('{{>p}}', {}, { p: 'a\n{{q}}' }), ['UNDEFINED_VARIABLE', 2, 1]);
      t.eq('section position', at('\n\n x{{#a}}{{/a}}', {}, undefined, { sections: true }), ['UNDEFINED_SECTION', 3, 3]);
      const named = (tpl, v, filters = {}) => {
        Object.assign(M.registry.filters, filters);
        try { M.render(tpl, v, undefined, { strict: true }); return 'no error'; } catch (e) { return e.message; } finally { for (const k of Object.keys(filters)) delete M.registry.filters[k]; }
      };
      t.eq('name without the filters', named('{{ a.b | trim }}', { a: {} }), 'mustache: undefined variable "a.b"');
      t.eq('a filter that gives undefined', named('{{ a | nothing }}', { a: 1 }, { nothing: () => undefined }), 'mustache: undefined variable "a"');
      let n = 0;
      const count = (v) => { n += 1; return v; };
      named('{{ a | count }}{{{ a | count }}}{{& a | count }}', { a: 1 }, { count });
      t.eq('a filter runs once for each variable tag', n, 3);
      n = 0;
      Object.assign(M.registry.filters, { count });
      M.render('{{#a | count}}x{{/a | count}}', { a: 1 }, undefined, { strict: { sections: true } });
      delete M.registry.filters.count;
      t.eq('and once for a section tag', n, 1);
      let calls = 0;
      M.render('{{f}}', { f: () => { calls += 1; return 'v'; } }, undefined, { strict: true });
      t.eq('a view function is called once', calls, 1);
      t.eq('problems in order', M.problems('{{a}}\n{{#b}}{{/b}} {{>p}}', {}), [
        { code: 'UNDEFINED_VARIABLE', name: 'a', line: 1, column: 1 },
        { code: 'UNDEFINED_SECTION', name: 'b', line: 2, column: 1 },
        { code: 'MISSING_PARTIAL', name: 'p', line: 2, column: 14 },
      ]);
      t.eq('problems repeat in lists', M.problems('{{#l}}{{x}}{{/l}}', { l: [{}, {}] }).length, 2);
      t.eq('problems with ignore', M.problems('{{a}}{{b}}', {}, undefined, { strict: { ignore: ['a'] } }).map((p) => p.name), ['b']);
      t.eq('problems of a clean template', M.problems('{{a}}', { a: 1 }), []);
      t.thrown('a normal strict render still throws afterwards', () => M.render('{{a}}', {}, undefined, { strict: true }), (e) => e.code === 'UNDEFINED_VARIABLE');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

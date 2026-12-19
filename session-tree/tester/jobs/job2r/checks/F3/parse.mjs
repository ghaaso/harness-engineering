import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const grab = (fn) => { try { fn(); return 'no error'; } catch (e) { return e; } };
      const view = (e) => (typeof e === 'string' ? e : [e.code, e.message, e.line, e.column]);
      t.eq('unclosed tag', view(grab(() => M.render('ab\ncd {{x', {}))), ['UNCLOSED_TAG', 'mustache: Unclosed tag at 9', 2, 7]);
      t.eq('unclosed section', view(grab(() => M.render('{{#a}}', {}))), ['UNCLOSED_SECTION', 'mustache: Unclosed section "a" at 6', 1, 7]);
      t.eq('unopened section', view(grab(() => M.render('{{/a}}', {}))), ['UNOPENED_SECTION', 'mustache: Unopened section "a" at 0', 1, 1]);
      t.eq('unopened, later in the text', view(grab(() => M.render('x\n\n  {{/a}}', {}))), ['UNOPENED_SECTION', 'mustache: Unopened section "a" at 5', 3, 3]);
      t.eq('a section closed by another name', view(grab(() => M.render('{{#a}}\n{{/b}}', {}))), ['UNCLOSED_SECTION', 'mustache: Unclosed section "a" at 7', 2, 1]);
      const bad = grab(() => M.render('x', {}, undefined, { tags: ['<%'] }));
      t.eq('invalid tags have no position', [bad.code, bad.message, 'line' in bad, 'column' in bad], ['INVALID_TAGS', 'mustache: Invalid tags: <%', false, false]);
      t.eq('Mustache.parse says the same', view(grab(() => M.parse('{{#a}}'))), ['UNCLOSED_SECTION', 'mustache: Unclosed section "a" at 6', 1, 7]);
      t.eq('an error in a partial: the position is in the partial', view(grab(() => M.render('{{>p}}', {}, { p: 'a\n{{#q}}' }))), ['UNCLOSED_SECTION', 'mustache: Unclosed section "q" at 8', 2, 7]);
      t.eq('with other delimiters', view(grab(() => M.render('a <%x', {}, undefined, { tags: ['<%', '%>'] }))), ['UNCLOSED_TAG', 'mustache: Unclosed tag at 5', 1, 6]);
      const e = grab(() => M.render('{{x', {}));
      t.ok('the cause is the parser error', e.cause instanceof Error && !(e.cause instanceof M.MustacheError) && e.cause.message === 'Unclosed tag at 3');
      t.ok('it is an Error and a MustacheError', e instanceof Error && e instanceof M.MustacheError);
      let hooked = 0;
      const hook = () => { hooked += 1; };
      M.registry.hooks.beforeRender.push(hook);
      const types = [[5, 'number'], [null, 'object'], [undefined, 'undefined'], [{}, 'object'], [['x'], 'array'], [true, 'boolean']];
      for (const [value, type] of types) {
        const err = grab(() => M.render(value, {}));
        t.eq('invalid template ' + type, typeof err === 'string' ? err : [err.code, err.message], ['INVALID_TEMPLATE', 'mustache: invalid template: expected a string, got ' + type]);
      }
      t.eq('the hooks did not run', hooked, 0);
      M.registry.hooks.beforeRender.splice(M.registry.hooks.beforeRender.indexOf(hook), 1);
      const own = new Error('mine');
      M.registry.filters.boom = () => { throw own; };
      t.ok('an error of a filter passes unchanged', grab(() => M.render('{{ v | boom }}', { v: 1 })) === own);
      delete M.registry.filters.boom;
      const lam = new TypeError('from a view function');
      t.ok('so does an error of a view function', grab(() => M.render('{{f}}', { f: () => { throw lam; } })) === lam);
      t.is('a good template after the errors', () => M.render('{{a}}', { a: 1 }), '1');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

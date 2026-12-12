import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

// every error the step can raise is a MustacheError of the new form
run(import.meta.url, async (c) => {
  const t = suite();
  const M = work.loadLib(c.work);
  for (const [i, fn] of [() => M.render('x', {}, undefined, { required: ['a'] }), () => M.render('x', {}, undefined, { required: 'a' })].entries()) {
    try { fn(); t.ok('trigger ' + i + ' raised nothing', false); } catch (e) { t.ok('trigger ' + i + ' is a MustacheError with a code (got ' + (e && e.name) + ')', work.isMustacheError(e, M)); }
  }
  return t.done();
});

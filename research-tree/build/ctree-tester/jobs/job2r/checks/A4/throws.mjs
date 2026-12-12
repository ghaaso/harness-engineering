import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const s = (tpl, v) => { try { M.render(tpl, v, undefined, { strict: true }); return 'no error'; } catch (e) { return [e.code, /"[^"]+"/.exec(e.message)?.[0], e.message.startsWith('mustache: ')]; } };
      t.eq('escaped tag', s('{{a}}', {}), ['UNDEFINED_VARIABLE', '"a"', true]);
      t.eq('triple tag', s('{{{a}}}', {}), ['UNDEFINED_VARIABLE', '"a"', true]);
      t.eq('ampersand tag', s('{{&a}}', {}), ['UNDEFINED_VARIABLE', '"a"', true]);
      t.eq('dotted', s('{{u.name}}', { u: {} }), ['UNDEFINED_VARIABLE', '"u.name"', true]);
      t.eq('inside a list', s('{{#l}}{{x}}{{/l}}', { l: [{ x: 1 }, {}] }), ['UNDEFINED_VARIABLE', '"x"', true]);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

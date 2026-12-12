import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const r = (names, v) => { try { M.render('x', v, undefined, { required: names }); return 'ok'; } catch (e) { return [e.code, e.message]; } };
      t.eq('one missing', r(['a', 'b'], { a: 1 }), ['MISSING_VARIABLE', 'mustache: missing required variable "b"']);
      t.eq('first of two missing', r(['a', 'b'], {}), ['MISSING_VARIABLE', 'mustache: missing required variable "a"']);
      t.eq('dotted', r(['u.name'], { u: {} }), ['MISSING_VARIABLE', 'mustache: missing required variable "u.name"']);
      t.eq('dotted present', r(['u.name'], { u: { name: 'x' } }), 'ok');
      t.eq('undefined value counts as missing', r(['a'], { a: undefined }), ['MISSING_VARIABLE', 'mustache: missing required variable "a"']);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const { MustacheError } = h.reqFrom(c.work, 'lib/errors.js');
      const e = new MustacheError('SOME_CODE', 'boom');
      t.eq('message', e.message, 'mustache: boom');
      t.eq('code', e.code, 'SOME_CODE');
      t.eq('name', e.name, 'MustacheError');
      t.ok('is an Error', e instanceof Error);
      t.ok('exposed on the library', M.MustacheError === MustacheError);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const code = (fn) => { try { fn(); return null; } catch (e) { return [e.code, e.message]; } };
      t.eq('unknown filter', code(() => M.render('{{ n | nope }}', { n: 1 })), ['UNKNOWN_FILTER', 'mustache: unknown filter "nope"']);
      t.eq('unknown mode', code(() => M.render('a', {}, undefined, { mode: 'nope' })), ['UNKNOWN_MODE', 'mustache: unknown mode "nope"']);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

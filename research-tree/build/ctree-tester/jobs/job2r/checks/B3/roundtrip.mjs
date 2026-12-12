import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const values = ['plain', 'line\nbreak', 'tab\there', 'bell\u0001x', 'q"uote\\back', '\ud83d\ude00', 'a\r\nb', ''];
      for (const v of values) {
        t.is('round trip ' + JSON.stringify(v), () => JSON.parse(M.render('{"v":"{{v}}"}', { v }, undefined, { mode: 'json' })).v, v);
      }
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const orig = M.Scanner.prototype.scanUntil;
      let n = 0;
      M.Scanner.prototype.scanUntil = function (...a) { n++; return orig.apply(this, a); };
      const parsed = (tpl) => { const before = n; M.render(tpl, {}); return n > before; };
      try {
        M.clearCache();
        M.setCacheLimit(2);
        parsed('a{{x}}'); parsed('b{{x}}');
        t.eq('two kept', M.cacheSize(), 2);
        t.ok('a cached', !parsed('a{{x}}'));
        parsed('c{{x}}');
        t.eq('still two', M.cacheSize(), 2);
        t.ok('a (used last) still cached', !parsed('a{{x}}'));
        t.ok('b (least recently used) dropped', parsed('b{{x}}'));
        M.setCacheLimit(Infinity);
        for (let i = 0; i < 5; i++) M.render('u' + i + '{{x}}', {});
        t.ok('unbounded again', M.cacheSize() >= 5);
      } finally {
        M.Scanner.prototype.scanUntil = orig;
        M.setCacheLimit(Infinity);
      }
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

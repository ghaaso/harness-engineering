import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const r = M.registry;
      const grab = (fn) => { try { fn(); return 'no error'; } catch (e) { return [e.code, e.message, e instanceof M.MustacheError]; } };
      t.eq('invalid filter name', grab(() => r.defineFilter('a b', () => 1)), ['INVALID_NAME', 'mustache: invalid filter name "a b"', true]);
      t.eq('invalid mode name', grab(() => r.defineMode('a b', () => 1)), ['INVALID_NAME', 'mustache: invalid mode name "a b"', true]);
      t.eq('a filter that is not a function', grab(() => r.defineFilter('ok1', 5)), ['INVALID_FUNCTION', 'mustache: filter "ok1" must be a function', true]);
      t.eq('a mode that is not a function', grab(() => r.defineMode('ok2', 5)), ['INVALID_FUNCTION', 'mustache: mode "ok2" must be a function', true]);
      t.eq('a filter defined twice', grab(() => r.defineFilter('trim', () => 1)), ['ALREADY_DEFINED', 'mustache: filter "trim" is already defined', true]);
      t.eq('a mode defined twice', grab(() => r.defineMode('html', () => 1)), ['ALREADY_DEFINED', 'mustache: mode "html" is already defined', true]);
      t.eq('an open quote', grab(() => M.render('{{ v | trim "x }}', { v: 1 })), ['UNTERMINATED_QUOTE', 'mustache: unterminated quote in filter arguments', true]);
      const load = (name, code) => {
        const d = h.copyWork(c.work);
        const e = h.path.join(d, 'lib', 'ext');
        for (const f of h.fs.readdirSync(e)) h.fs.rmSync(h.path.join(e, f), { recursive: true, force: true });
        h.fs.writeFileSync(h.path.join(e, name), code);
        try { h.loadLib(d); return 'loaded'; } catch (err) { return err; }
      };
      const bad = load('bad.js', 'module.exports = 5;');
      t.eq('an extension that is not a function', [bad.code, bad.message], ['EXTENSION_INVALID', 'mustache: extension "bad" must export a function']);
      const boom = load('boom.js', "module.exports = function () { throw new Error('boom'); };");
      t.eq('an extension that fails', [boom.code, boom.message, boom.cause && boom.cause.message], ['EXTENSION_FAILED', 'mustache: extension "boom" failed: boom', 'boom']);
      const syn = load('syn.js', 'module.exports = ;');
      t.eq('an extension that does not parse', [syn.code, syn.cause instanceof SyntaxError], ['EXTENSION_FAILED', true]);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

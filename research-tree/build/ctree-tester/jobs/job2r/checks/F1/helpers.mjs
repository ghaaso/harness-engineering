import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const dir = h.copyWork(c.work);
      const ext = h.path.join(dir, 'lib', 'ext');
      for (const f of h.fs.readdirSync(ext)) h.fs.rmSync(h.path.join(ext, f), { recursive: true, force: true });
      const put = (name, code) => h.fs.writeFileSync(h.path.join(ext, name), code);
      const mark = (name) => "module.exports = function (M) { M.seen = (M.seen || []).concat('" + name + "'); };";
      put('a-one.js', mark('a'));
      put('_helper.js', "throw new Error('a helper is not an extension');");
      put('.hidden.js', "throw new Error('a dot file is not an extension');");
      put('c-two.js', mark('c'));
      put('readme.md', 'not code');
      h.fs.mkdirSync(h.path.join(ext, 'dir.js'));
      put('dir.js/index.js', "throw new Error('a directory is not an extension');");
      put('mod.mjs', "throw new Error('only .js files are extensions');");
      const L = h.loadLib(dir);
      t.eq('only the plain .js files', [...L.extensions].sort(), ['a-one', 'c-two']);
      t.eq('and they were called', [...L.seen].sort(), ['a', 'c']);
      t.ok('the list is frozen', Object.isFrozen(L.extensions));
      t.eq('the directory', L.extensionsDir, ext);
      t.ok('hasExtension', L.hasExtension('a-one') === true && L.hasExtension('c-two') === true && L.hasExtension('_helper') === false && L.hasExtension('nope') === false);
      const load = (name, code, more) => {
        const d = h.copyWork(c.work);
        const e = h.path.join(d, 'lib', 'ext');
        for (const f of h.fs.readdirSync(e)) h.fs.rmSync(h.path.join(e, f), { recursive: true, force: true });
        h.fs.writeFileSync(h.path.join(e, name), code);
        if (more) h.fs.writeFileSync(h.path.join(e, more[0]), more[1]);
        try { h.loadLib(d); return 'loaded'; } catch (err) { return [err instanceof Error, err.message]; }
      };
      t.eq('not a function', load('bad.js', 'module.exports = 5;'), [true, 'mustache: extension "bad" must export a function']);
      t.eq('an object is not a function', load('obj.js', 'module.exports = { a: 1 };'), [true, 'mustache: extension "obj" must export a function']);
      t.eq('a function that throws', load('boom.js', "module.exports = function () { throw new Error('boom'); };"), [true, 'mustache: extension "boom" failed: boom']);
      const syntax = load('syn.js', 'module.exports = ;');
      t.ok('a file that does not parse', Array.isArray(syntax) && syntax[1].startsWith('mustache: extension "syn" failed: '));
      const dirS = h.copyWork(c.work);
      for (const f of h.fs.readdirSync(h.path.join(dirS, 'lib', 'ext'))) h.fs.rmSync(h.path.join(dirS, 'lib', 'ext', f), { recursive: true, force: true });
      for (const f of ['a-one.js', 'c-two.js']) h.fs.cpSync(h.path.join(ext, f), h.path.join(dirS, 'lib', 'ext', f));
      const skip2 = (value) => {
        process.env.MUSTACHE_EXT_SKIP = value;
        try { const L2 = h.loadLib(h.copyWork(dirS)); return [L2.extensions, L2.hasExtension('a-one')]; } finally { delete process.env.MUSTACHE_EXT_SKIP; }
      };
      t.eq('MUSTACHE_EXT_SKIP', skip2(' a-one , nope ,'), [['c-two'], false]);
      t.eq('MUSTACHE_EXT_SKIP with two names', skip2('a-one,c-two')[0], []);
      t.eq('an empty MUSTACHE_EXT_SKIP', [...skip2('')[0]].sort(), ['a-one', 'c-two']);
      const only = (value) => { process.env.MUSTACHE_EXT_ONLY = value; try { return h.loadLib(h.copyWork(dirS)).extensions; } finally { delete process.env.MUSTACHE_EXT_ONLY; } };
      t.eq('MUSTACHE_EXT_ONLY', only('c-two'), ['c-two']);
      t.eq('MUSTACHE_EXT_ONLY with spaces and an unknown name', only(' c-two , nothing ,'), ['c-two']);
      t.eq('an empty MUSTACHE_EXT_ONLY is no restriction', [...only('')].sort(), ['a-one', 'c-two']);
      process.env.MUSTACHE_EXT_ONLY = 'a-one,c-two';
      process.env.MUSTACHE_EXT_SKIP = 'a-one';
      try { t.eq('skip wins over only', h.loadLib(h.copyWork(dirS)).extensions, ['c-two']); } finally { delete process.env.MUSTACHE_EXT_ONLY; delete process.env.MUSTACHE_EXT_SKIP; }
      const info = L.extensionInfo('c-two');
      t.eq('extensionInfo', info && [info.name, info.file, typeof info.index], ['c-two', h.path.join(ext, 'c-two.js'), 'number']);
      t.eq('the index is the place in the list', L.extensions[info.index], 'c-two');
      t.eq('an extension that is not loaded', L.extensionInfo('nope'), undefined);
      info.name = 'changed';
      t.eq('the object is a copy', L.extensionInfo('c-two').name, 'c-two');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

import fs from 'node:fs';
import path from 'node:path';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const log = [];
      const b = (ctx) => { log.push('b:' + ctx.template); ctx.template += '!'; };
      const a = (ctx) => { log.push('a:' + ctx.output); ctx.output = ctx.output.toUpperCase(); };
      M.registry.hooks.beforeRender.push(b);
      M.registry.hooks.afterRender.push(a);
      try {
        t.is('both hooks', () => M.render('x{{n}}', { n: 'y' }), 'XY!');
        t.eq('hook log', log, ['b:x{{n}}', 'a:xy!']);
      } finally {
        M.registry.hooks.beforeRender.splice(M.registry.hooks.beforeRender.indexOf(b), 1);
        M.registry.hooks.afterRender.splice(M.registry.hooks.afterRender.indexOf(a), 1);
      }
      let seen;
      M.registry.filters.peek = () => { seen = M.registry.current; return 'p'; };
      t.is('peek', () => M.render('{{ n | peek }}', { n: 1 }, undefined, { marker: 7 }), 'p');
      t.eq('current during render', seen && seen.marker, 7);
      t.eq('current outside render', M.registry.current, null);
      delete M.registry.filters.peek;
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path });
  return t.done();
});

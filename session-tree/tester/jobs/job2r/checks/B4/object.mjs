import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const at = (tpl, v, p, maxDepth) => { try { M.render(tpl, v, p, { maxDepth }); return 'ok'; } catch (e) { return [e.code, e.message, e.kind, e.tag, e.limit, e.depth]; } };
      const nest = '{{#a}}{{#b}}x{{/b}}{{/a}}';
      const view = { a: { b: 1 } };
      t.eq('sections limit', at(nest, view, undefined, { sections: 1 }), ['DEPTH_EXCEEDED', 'mustache: sections nested deeper than 1', 'section', 'b', 1, 2]);
      t.eq('sections limit, enough', at(nest, view, undefined, { sections: 2 }), 'ok');
      t.eq('partials limit', at('{{>a}}', {}, { a: '{{>b}}', b: 'y' }, { partials: 1 }), ['DEPTH_EXCEEDED', 'mustache: partials nested deeper than 1', 'partial', 'b', 1, 2]);
      t.eq('a sections limit does not count partials', at('{{#a}}{{>p}}{{/a}}', { a: 1 }, { p: 'y' }, { sections: 1 }), 'ok');
      t.eq('a partials limit does not count sections', at('{{>p}}', { a: 1 }, { p: '{{#a}}{{#a}}y{{/a}}{{/a}}' }, { partials: 1 }), 'ok');
      t.eq('total counts both', at('{{#a}}{{>p}}{{/a}}', { a: 1 }, { p: '{{#a}}x{{/a}}' }, { total: 2 }), ['DEPTH_EXCEEDED', 'mustache: nesting deeper than 2', 'section', 'a', 2, 3]);
      t.eq('the total is checked first', at(nest, view, undefined, { total: 1, sections: 1 }), ['DEPTH_EXCEEDED', 'mustache: nesting deeper than 1', 'section', 'b', 1, 2]);
      t.eq('inverted sections are not counted', at('{{^a}}{{^b}}x{{/b}}{{/a}}', {}, undefined, { total: 1 }), 'ok');
      t.eq('inverted: true counts them', at('{{^a}}{{^b}}x{{/b}}{{/a}}', {}, undefined, { total: 1, inverted: true }), ['DEPTH_EXCEEDED', 'mustache: nesting deeper than 1', 'section', 'b', 1, 2]);
      t.eq('inverted: false', at('{{^a}}{{^b}}x{{/b}}{{/a}}', {}, undefined, { total: 1, inverted: false }), 'ok');
      t.eq('an empty object is no limit', at(nest, view, undefined, {}), 'ok');
      t.eq('list items add nothing', at('{{#l}}{{#m}}x{{/m}}{{/l}}', { l: [{ m: 1 }, { m: 1 }] }, undefined, { sections: 2 }), 'ok');
      const bad = (maxDepth) => { const r = at('x', {}, undefined, maxDepth); return r === 'ok' ? r : r.slice(0, 2); };
      t.eq('unknown key', bad({ depth: 2 }), ['INVALID_OPTION', 'mustache: unknown maxDepth option "depth"']);
      t.eq('bad sections', bad({ sections: 0 }), ['INVALID_OPTION', 'mustache: maxDepth option "sections" must be a whole number of at least 1']);
      t.eq('bad partials', bad({ partials: 'x' }), ['INVALID_OPTION', 'mustache: maxDepth option "partials" must be a whole number of at least 1']);
      t.eq('bad total', bad({ total: 1.5 }), ['INVALID_OPTION', 'mustache: maxDepth option "total" must be a whole number of at least 1']);
      t.eq('null inside', bad({ total: null }), ['INVALID_OPTION', 'mustache: maxDepth option "total" must be a whole number of at least 1']);
      t.eq('bad inverted', bad({ inverted: 1 }), ['INVALID_OPTION', 'mustache: maxDepth option "inverted" must be true or false']);
      t.eq('unknown keys come first', bad({ inverted: 1, zzz: 1 }), ['INVALID_OPTION', 'mustache: unknown maxDepth option "zzz"']);
      t.eq('then sections, partials, total', bad({ total: 0, sections: 0 }), ['INVALID_OPTION', 'mustache: maxDepth option "sections" must be a whole number of at least 1']);
      t.eq('undefined keys are fine', bad({ sections: undefined, inverted: undefined }), 'ok');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

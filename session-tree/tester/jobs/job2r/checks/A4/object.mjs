import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const r = (tpl, strict, v = {}, p) => M.render(tpl, v, p, { strict });
      const err = (tpl, strict, v = {}, p) => { try { r(tpl, strict, v, p); return 'no error'; } catch (e) { return [e.code, e.message]; } };
      t.eq('undefined section', err('x{{#a}}y{{/a}}', { sections: true }), ['UNDEFINED_SECTION', 'mustache: undefined section "a"']);
      t.eq('undefined inverted section', err('{{^a}}y{{/a}}', { sections: true }), ['UNDEFINED_SECTION', 'mustache: undefined section "a"']);
      t.eq('false and null are values', err('{{#a}}x{{/a}}{{^b}}y{{/b}}', { sections: true }, { a: false, b: null }), 'no error');
      t.is('true alone does not check sections', () => r('{{#a}}x{{/a}}', true), '');
      t.eq('missing partial', err('{{>p}}', { partials: true }, {}, {}), ['MISSING_PARTIAL', 'mustache: missing partial "p"']);
      t.eq('null partial', err('{{>p}}', { partials: true }, {}, { p: null }), ['MISSING_PARTIAL', 'mustache: missing partial "p"']);
      t.eq('no partials at all', err('{{>p}}', { partials: true }), ['MISSING_PARTIAL', 'mustache: missing partial "p"']);
      t.eq('partial function returning nothing', err('{{>p}}', { partials: true }, {}, () => undefined), ['MISSING_PARTIAL', 'mustache: missing partial "p"']);
      t.eq('partial present', err('{{>p}}', { partials: true }, {}, { p: 'x' }), 'no error');
      t.is('true alone does not check partials', () => r('[{{>p}}]', true), '[]');
      t.is('variables off', () => r('{{a}}', { variables: false, sections: true }), '');
      t.eq('variables on by default in the object form', err('{{a}}', { sections: true }), ['UNDEFINED_VARIABLE', 'mustache: undefined variable "a"']);
      t.eq('ignore by name', err('{{a}}', { ignore: ['a'] }), 'no error');
      t.eq('ignore by pattern', err('{{meta.x}}{{meta.y.z}}', { ignore: ['meta.*'] }), 'no error');
      t.eq('a pattern needs the dot', err('{{metadata}}', { ignore: ['meta.*'] }), ['UNDEFINED_VARIABLE', 'mustache: undefined variable "metadata"']);
      t.eq('ignore covers sections', err('{{#a}}{{/a}}', { sections: true, ignore: ['a'] }), 'no error');
      t.eq('ignore covers partials', err('{{>p}}', { partials: true, ignore: ['p'] }), 'no error');
      t.eq('strict must be true, false or an object', err('x', 'yes'), ['INVALID_OPTION', 'mustache: strict must be true, false or an object']);
      t.eq('unknown key', err('x', { loud: true }), ['INVALID_OPTION', 'mustache: unknown strict option "loud"']);
      t.eq('not a boolean', err('x', { sections: 1 }), ['INVALID_OPTION', 'mustache: strict option "sections" must be true or false']);
      t.eq('ignore not an array', err('x', { ignore: 'a' }), ['INVALID_OPTION', 'mustache: strict option "ignore" must be an array of names']);
      t.eq('ignore of numbers', err('x', { ignore: [1] }), ['INVALID_OPTION', 'mustache: strict option "ignore" must be an array of names']);
      t.is('false is off', () => r('[{{a}}]', false), '[]');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

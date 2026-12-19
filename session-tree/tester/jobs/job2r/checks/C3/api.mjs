import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const err = (fn) => { try { fn(); return 'no error'; } catch (e) { return [e.code, e.message]; } };
      const q = (v, shellOptions, mode = 'shell') => M.render('{{v}}', { v }, undefined, { mode, shellOptions });
      t.eq('NUL in the mode', err(() => q('a\u0000b')), ['INVALID_VALUE', 'mustache: a shell word cannot contain a NUL character']);
      t.eq('NUL in any style', err(() => q('a\u0000b', { style: 'ansi' })), ['INVALID_VALUE', 'mustache: a shell word cannot contain a NUL character']);
      t.eq('NUL in a number-like text', err(() => M.shell.quote('\u0000')), ['INVALID_VALUE', 'mustache: a shell word cannot contain a NUL character']);
      t.eq('NUL in a raw tag is not looked at', err(() => M.render('{{{v}}}', { v: 'a\u0000b' }, undefined, { mode: 'shell' })), 'no error');
      const bad = (shellOptions, mode = 'shell') => err(() => M.render('x', {}, undefined, { mode, shellOptions }));
      t.eq('not an object', bad('x'), ['INVALID_OPTION', 'mustache: shellOptions must be an object']);
      t.eq('null', bad(null), ['INVALID_OPTION', 'mustache: shellOptions must be an object']);
      t.eq('unknown key', bad({ quote: 1 }), ['INVALID_OPTION', 'mustache: unknown shell option "quote"']);
      t.eq('bad style', bad({ style: 'fish' }), ['INVALID_OPTION', 'mustache: shell option "style" must be "single", "double" or "ansi"']);
      t.eq('bad safe', bad({ safe: 'yes' }), ['INVALID_OPTION', 'mustache: shell option "safe" must be true or false']);
      t.eq('unknown keys first, then the style', bad({ style: 'x', zzz: 1 }), ['INVALID_OPTION', 'mustache: unknown shell option "zzz"']);
      t.eq('ignored in another mode', bad({ style: 'fish' }, 'html'), 'no error');
      t.is('Mustache.shell.quote', () => M.shell.quote('a b'), "'a b'");
      t.is('quote with options', () => M.shell.quote('a b', { style: 'double' }), '"a b"');
      t.is('quote of a bare word', () => M.shell.quote('abc', { safe: true }), 'abc');
      t.eq('quote checks the options', err(() => M.shell.quote('a', { style: 'x' })), ['INVALID_OPTION', 'mustache: shell option "style" must be "single", "double" or "ansi"']);
      t.is('shquote', () => M.render('{{{ v | shquote }}}', { v: 'a b' }), "'a b'");
      t.is('shquote with words', () => M.render('{{{ v | shquote double safe }}}', { v: 'a b' }), '"a b"');
      t.is('shquote, safe', () => M.render('{{{ v | shquote safe }}}', { v: 'ab' }), 'ab');
      t.is('shquote ignores other words', () => M.render('{{{ v | shquote loud }}}', { v: 'a' }), "'a'");
      t.is('shwords', () => M.render('{{{ v | shwords }}}', { v: ['a b', 'c', 'd e'] }), "'a b' 'c' 'd e'");
      t.is('shwords with a style', () => M.render('{{{ v | shwords double }}}', { v: ['a b', 'c'] }), '"a b" "c"');
      t.is('shwords with safe', () => M.render('{{{ v | shwords safe }}}', { v: ['a b', 'c'] }), "'a b' c");
      t.is('shwords of an empty list', () => M.render('[{{{ v | shwords }}}]', { v: [] }), '[]');
      t.is('shwords of one value', () => M.render('{{{ v | shwords }}}', { v: 'a b' }), "'a b'");
      t.eq('shwords checks each item for NUL', err(() => M.render('{{{ v | shwords }}}', { v: ['a', 'b\u0000'] })), ['INVALID_VALUE', 'mustache: a shell word cannot contain a NUL character']);
      const cmd = M.render('printf "%s|" {{{ v | shwords ansi }}}', { v: ['a b', "c'd", 'e\nf'] });
      t.eq('the words read back', h.spawn('bash', [], { input: cmd + '\n' }).stdout, "a b|c'd|e\nf|");
      t.is('missing value', () => M.render('[{{{ v | shquote }}}]', {}), '[]');
      t.ok('listed', ['shquote', 'shwords'].every((n) => M.registry.filterNames().includes(n)));
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});

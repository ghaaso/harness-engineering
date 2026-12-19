export const WF = {
  'F1.helpers': {
    body: (c, M, t, h) => {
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
    },
    mutant: { file: 'lib/index.js', from: '!/^[_.]/.test(entry.name)', to: '!/^[.]/.test(entry.name)' },
  },
  'F1.esm': {
    body: async (c, M, t, h) => {
      const L = h.loadLib(c.work);
      const esm = await import(h.pathToFileURL(h.path.join(c.work, 'lib', 'index.mjs')).href);
      t.ok('the default export is the same object', esm.default === L);
      t.eq('render', esm.render('{{a}}', { a: '<' }), '&lt;');
      t.eq('parse', esm.parse('x{{a}}').length, 2);
      t.eq('escape', esm.escape('<'), '&lt;');
      t.eq('clearCache', typeof esm.clearCache, 'function');
      const original = L.render;
      L.render = () => 'patched';
      try {
        t.eq('the named render calls through at call time', esm.render('x'), 'patched');
      } finally {
        L.render = original;
      }
      const p = JSON.parse(h.fs.readFileSync(h.path.join(c.work, 'package.json'), 'utf8'));
      t.eq('scripts.test', p.scripts.test, 'node --test');
      t.ok('other scripts stay', typeof p.scripts.build === 'string' && typeof p.scripts['test-unit'] === 'string');
      t.eq('exports esm', p.exports['./esm'], './lib/index.mjs');
      t.eq('exports keeps the rest', [p.exports['./*'], p.exports['.'].import], ['./*', './mustache.mjs']);
      const lines = h.fs.readFileSync(h.path.join(c.work, 'docs', 'EXTENSIONS.md'), 'utf8').split('\n');
      t.eq('the docs file starts with a title and an empty line', [lines[0], lines[1]], ['# Extensions', '']);
      t.ok('and a sentence', typeof lines[2] === 'string' && lines[2].length > 10);
    },
    mutant: { file: 'lib/index.mjs', from: 'export const render = (...args) => Mustache.render(...args);', to: 'export const render = Mustache.render;' },
  },
  'F2.quotes': {
    body: (c, M, t) => {
      M.registry.filters.args = (v, ...a) => JSON.stringify(a);
      const f = (tag, v = 1) => M.render('{{{ v | ' + tag + ' }}}', { v });
      t.is('words and quoted words', () => f('args "a b" c'), '["a b","c"]');
      t.is('a pipe inside quotes', () => f('args "x|y" | trim'), '["x|y"]');
      t.is('escaped quotes', () => f('args "say \\"hi\\""'), '["say \\"hi\\""]');
      t.is('an escaped backslash', () => f('args "a\\\\b"'), '["a\\\\b"]');
      t.is('an empty quoted word', () => f('args "" x ""'), '["","x",""]');
      t.is('quoted text inside a word', () => f('args ab"cd ef"gh'), '["abcd efgh"]');
      t.is('spaces between the words', () => f('args   a    "b  c"   d  '), '["a","b  c","d"]');
      t.is('no arguments', () => f('args'), '[]');
      t.is('two filters with quotes', () => f('args "1 2" | args'), '[]');
      t.thrown('an open quote', () => f('args "open'), (e) => e.message === 'mustache: unterminated quote in filter arguments');
      t.thrown('an open quote after an escape', () => f('args "a\\"'), (e) => e.message === 'mustache: unterminated quote in filter arguments');
      t.thrown('also for a missing value', () => M.render('{{ v | args "open }}', {}), (e) => e.message === 'mustache: unterminated quote in filter arguments');
      t.is('a quoted pipe in a section tag', () => M.render('{{#v | args "a|b"}}[{{{.}}}]{{/v | args "a|b"}}', { v: 1 }), '[["a|b"]]');
      delete M.registry.filters.args;
    },
    mutant: { file: 'lib/core.js', from: "if (part[i] === '\\\\' && i + 1 < part.length) i++;", to: '' },
  },
  'F2.define': {
    body: (c, M, t) => {
      const r = M.registry;
      const msg = (fn) => { try { fn(); return 'no error'; } catch (e) { return e.message; } };
      t.ok('defineFilter returns the registry', r.defineFilter('twice', (v) => String(v) + String(v)) === r);
      t.is('and the filter works', () => M.render('{{ v | twice }}', { v: 'ab' }), 'abab');
      t.eq('already defined', msg(() => r.defineFilter('twice', (v) => v)), 'mustache: filter "twice" is already defined');
      t.ok('replace', r.defineFilter('twice', () => 'new', { replace: true }) === r && M.render('{{ v | twice }}', { v: 'ab' }) === 'new');
      t.eq('replace must be true', msg(() => r.defineFilter('twice', () => 'x', { replace: 1 })), 'mustache: filter "twice" is already defined');
      t.eq('a built-in is already defined', msg(() => r.defineFilter('trim', (v) => v)), 'mustache: filter "trim" is already defined');
      for (const bad of ['', 'a b', '1x', '-x', 'a.b', 5, null, undefined]) {
        t.eq('invalid name ' + String(bad), msg(() => r.defineFilter(bad, () => 1)), 'mustache: invalid filter name "' + bad + '"');
      }
      t.eq('names with a dash and digits are fine', msg(() => r.defineFilter('a-b_9', () => 1)), 'no error');
      t.eq('the function must be a function', msg(() => r.defineFilter('notfn', 'x')), 'mustache: filter "notfn" must be a function');
      t.eq('the name is checked before the function', msg(() => r.defineFilter('bad name', 'x')), 'mustache: invalid filter name "bad name"');
      t.eq('the function is checked before the duplicate', msg(() => r.defineFilter('twice', 5)), 'mustache: filter "twice" must be a function');
      t.ok('defineMode returns the registry', r.defineMode('shout', (s) => String(s).toUpperCase() + '!') === r);
      t.is('and the mode works', () => M.render('{{x}}|{{{x}}}', { x: 'a<' }, undefined, { mode: 'shout' }), 'A<!|a<');
      t.eq('mode already defined', msg(() => r.defineMode('shout', () => '')), 'mustache: mode "shout" is already defined');
      t.eq('the html mode is defined', msg(() => r.defineMode('html', () => '')), 'mustache: mode "html" is already defined');
      t.eq('mode replace', msg(() => r.defineMode('shout', () => 'z', { replace: true })), 'no error');
      t.eq('invalid mode name', msg(() => r.defineMode('a b', () => '')), 'mustache: invalid mode name "a b"');
      t.eq('the mode must be a function', msg(() => r.defineMode('m2', {})), 'mustache: mode "m2" must be a function');
      const names = r.filterNames();
      t.ok('filterNames is sorted and has the names', names.join() === [...names].sort().join() && ['a-b_9', 'trim', 'twice'].every((n) => names.includes(n)));
      t.ok('modeNames is sorted and has the names', r.modeNames().join() === [...r.modeNames()].sort().join() && ['html', 'shout'].every((n) => r.modeNames().includes(n)));
      t.eq('an object that was assigned directly is listed too', (r.filters.direct = (v) => v, r.filterNames().includes('direct')), true);
      for (const name of ['constructor', 'toString', 'hasOwnProperty', '__proto__', 'valueOf']) {
        t.eq('not a filter: ' + name, msg(() => M.render('{{ v | ' + name + ' }}', { v: 1 })), 'mustache: unknown filter "' + name + '"');
        t.eq('not a mode: ' + name, msg(() => M.render('x', {}, undefined, { mode: name })), 'mustache: unknown mode "' + name + '"');
      }
      for (const name of ['twice', 'a-b_9', 'direct']) delete r.filters[name];
      delete r.escapers.shout;
    },
    mutant: { file: 'lib/core.js', from: 'if (has(registry[key], name) && !(options && options.replace === true))', to: 'if (false)' },
  },
  'F2.chain': {
    body: (c, M, t) => {
      const r = M.registry;
      const calls = [];
      r.filters.nothing = () => { calls.push('nothing'); return undefined; };
      r.filters.nul = () => { calls.push('nul'); return null; };
      r.filters.mark = (v) => { calls.push('mark'); return v + '!'; };
      t.is('a filter that returns undefined ends the chain', () => M.render('[{{ v | nothing | mark }}]', { v: 1 }), '[]');
      t.eq('and the next one was not called', calls, ['nothing']);
      calls.length = 0;
      t.is('null too', () => M.render('[{{ v | nul | mark }}]', { v: 1 }), '[]');
      t.eq('not called either', calls, ['nul']);
      t.thrown('an unknown filter after the end of the chain is still an error', () => M.render('{{ v | nul | nope }}', { v: 1 }), (e) => e.message === 'mustache: unknown filter "nope"');
      r.filters.zero = () => 0;
      t.is('zero is shown', () => M.render('[{{ v | zero | mark }}]', { v: 1 }), '[0!]');
      t.is('an inverted section with filters', () => M.render('{{^v | nothing}}none{{/v | nothing}}', { v: 1 }), 'none');
      t.is('an inverted section with a value', () => M.render('{{^v | mark}}none{{/v | mark}}', { v: 1 }), '');
      r.filters.wrapin = (x) => [x, x + 1];
      t.is('a section over a list', () => M.render('{{#v | wrapin}}<{{.}}>{{/v | wrapin}}', { v: 1 }), '<1><2>');
      t.is('config.escape wins over the mode', () => M.render('{{x}}', { x: 'a' }, undefined, { mode: 'html', escape: (s) => '[' + s + ']' }), '[a]');
      t.thrown('but the mode is still checked', () => M.render('{{x}}', { x: 'a' }, undefined, { mode: 'nope', escape: (s) => s }), (e) => e.message === 'mustache: unknown mode "nope"');
      t.is('a config.escape that is not a function does not win', () => M.render('{{x}}', { x: '<' }, undefined, { mode: 'html', escape: 'no' }), '&lt;');
      t.is('whitespace and no spaces around the pipes', () => M.render('{{v|mark|mark}}{{  v  |  mark  }}', { v: 'a' }), 'a!!a!');
      for (const name of ['nothing', 'nul', 'mark', 'zero', 'wrapin']) delete r.filters[name];
    },
    mutant: { file: 'lib/core.js', from: "if (typeof cfg.escape !== 'function') cfg = Object.assign({}, cfg, { escape: registry.escapers[cfg.mode] });", to: 'cfg = Object.assign({}, cfg, { escape: registry.escapers[cfg.mode] });' },
  },
  'F3.shape': {
    body: (c, M, t) => {
      const { MustacheError } = M;
      const code = (fn) => { try { fn(); return 'no error'; } catch (e) { return [e.code, e.message, e instanceof MustacheError]; } };
      for (const ok of ['A', 'A1', 'A_B2', 'UNKNOWN_FILTER', 'X9_Y_Z']) t.eq('valid code ' + ok, code(() => new MustacheError(ok, 'd')), 'no error');
      for (const bad of ['', 'a', 'A b', 'A__B', 'A_', '_A', '1A', 'aB', 5, null, undefined]) {
        t.eq('invalid code ' + JSON.stringify(bad), code(() => new MustacheError(bad, 'd')), ['INVALID_ERROR_CODE', 'mustache: invalid error code "' + String(bad) + '"', true]);
      }
      const plain = new MustacheError('A', 'd');
      t.ok('line, column and cause are absent unless given', !('line' in plain) && !('column' in plain) && plain.cause === undefined);
      const cause = new Error('inner');
      const e = new MustacheError('B', 'd', { cause, line: 3, column: 9 });
      t.eq('options', [e.cause === cause, e.line, e.column], [true, 3, 9]);
      t.eq('a line alone', [new MustacheError('B', 'd', { line: 1 }).line, 'column' in new MustacheError('B', 'd', { line: 1 })], [1, false]);
      const rest = (o) => { const { name, ...others } = o; return others; };
      t.eq('toJSON without a position', rest(plain.toJSON()), { code: 'A', message: 'mustache: d' });
      t.eq('toJSON with a position', rest(e.toJSON()), { code: 'B', message: 'mustache: d', line: 3, column: 9 });
      t.eq('JSON.stringify uses it', rest(JSON.parse(JSON.stringify(e))), { code: 'B', message: 'mustache: d', line: 3, column: 9 });
      t.ok('toString', /^[A-Za-z]+ \[B\]: mustache: d$/.test(String(e)) && String(e).endsWith('[B]: mustache: d'));
      t.ok('is', MustacheError.is(e) && !MustacheError.is(new Error('x')) && !MustacheError.is({ code: 'A' }) && !MustacheError.is(null) && !MustacheError.is(undefined));
      class Sub extends MustacheError {}
      t.ok('is, for a subclass', MustacheError.is(new Sub('C', 'd')));
      t.ok('stack', typeof plain.stack === 'string' && plain.stack.includes('mustache: d'));
    },
    mutant: { file: 'lib/errors.js', from: 'if (this.line !== undefined) { out.line = this.line; out.column = this.column; }', to: '' },
  },
  'F3.parse': {
    body: (c, M, t) => {
      const grab = (fn) => { try { fn(); return 'no error'; } catch (e) { return e; } };
      const view = (e) => (typeof e === 'string' ? e : [e.code, e.message, e.line, e.column]);
      t.eq('unclosed tag', view(grab(() => M.render('ab\ncd {{x', {}))), ['UNCLOSED_TAG', 'mustache: Unclosed tag at 9', 2, 7]);
      t.eq('unclosed section', view(grab(() => M.render('{{#a}}', {}))), ['UNCLOSED_SECTION', 'mustache: Unclosed section "a" at 6', 1, 7]);
      t.eq('unopened section', view(grab(() => M.render('{{/a}}', {}))), ['UNOPENED_SECTION', 'mustache: Unopened section "a" at 0', 1, 1]);
      t.eq('unopened, later in the text', view(grab(() => M.render('x\n\n  {{/a}}', {}))), ['UNOPENED_SECTION', 'mustache: Unopened section "a" at 5', 3, 3]);
      t.eq('a section closed by another name', view(grab(() => M.render('{{#a}}\n{{/b}}', {}))), ['UNCLOSED_SECTION', 'mustache: Unclosed section "a" at 7', 2, 1]);
      const bad = grab(() => M.render('x', {}, undefined, { tags: ['<%'] }));
      t.eq('invalid tags have no position', [bad.code, bad.message, 'line' in bad, 'column' in bad], ['INVALID_TAGS', 'mustache: Invalid tags: <%', false, false]);
      t.eq('Mustache.parse says the same', view(grab(() => M.parse('{{#a}}'))), ['UNCLOSED_SECTION', 'mustache: Unclosed section "a" at 6', 1, 7]);
      t.eq('an error in a partial: the position is in the partial', view(grab(() => M.render('{{>p}}', {}, { p: 'a\n{{#q}}' }))), ['UNCLOSED_SECTION', 'mustache: Unclosed section "q" at 8', 2, 7]);
      t.eq('with other delimiters', view(grab(() => M.render('a <%x', {}, undefined, { tags: ['<%', '%>'] }))), ['UNCLOSED_TAG', 'mustache: Unclosed tag at 5', 1, 6]);
      const e = grab(() => M.render('{{x', {}));
      t.ok('the cause is the parser error', e.cause instanceof Error && !(e.cause instanceof M.MustacheError) && e.cause.message === 'Unclosed tag at 3');
      t.ok('it is an Error and a MustacheError', e instanceof Error && e instanceof M.MustacheError);
      let hooked = 0;
      const hook = () => { hooked += 1; };
      M.registry.hooks.beforeRender.push(hook);
      const types = [[5, 'number'], [null, 'object'], [undefined, 'undefined'], [{}, 'object'], [['x'], 'array'], [true, 'boolean']];
      for (const [value, type] of types) {
        const err = grab(() => M.render(value, {}));
        t.eq('invalid template ' + type, typeof err === 'string' ? err : [err.code, err.message], ['INVALID_TEMPLATE', 'mustache: invalid template: expected a string, got ' + type]);
      }
      t.eq('the hooks did not run', hooked, 0);
      M.registry.hooks.beforeRender.splice(M.registry.hooks.beforeRender.indexOf(hook), 1);
      const own = new Error('mine');
      M.registry.filters.boom = () => { throw own; };
      t.ok('an error of a filter passes unchanged', grab(() => M.render('{{ v | boom }}', { v: 1 })) === own);
      delete M.registry.filters.boom;
      const lam = new TypeError('from a view function');
      t.ok('so does an error of a view function', grab(() => M.render('{{f}}', { f: () => { throw lam; } })) === lam);
      t.is('a good template after the errors', () => M.render('{{a}}', { a: 1 }), '1');
    },
    mutant: { file: 'lib/core.js', from: 'column: head.length - head.lastIndexOf(\'\\n\')', to: 'column: head.length' },
  },
  'F3.convert': {
    body: (c, M, t, h) => {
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
    },
    mutant: { file: 'lib/core.js', from: "'ALREADY_DEFINED'", to: "'DUPLICATE'" },
  },
};

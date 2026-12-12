// The "works" checks and the changed version (mutant) that must fail each. Bodies are written out into checks/<step>/<name>.mjs by gen.mjs.
// A body is (c, M, t, h): the context, the work copy's library, the assertion suite, helpers.
const R = String.raw;
export const WORKS = {
  // ---------------- foundation
  'F1.loader': {
    body: (c, M, t, h) => {
      const dir = h.copyWork(c.work);
      const ext = h.path.join(dir, 'lib', 'ext');
      for (const f of h.fs.readdirSync(ext)) if (f.endsWith('.js')) h.fs.rmSync(h.path.join(ext, f));
      h.fs.writeFileSync(h.path.join(ext, 'b-two.js'), "module.exports = function (M) { M.order = (M.order || []).concat('b'); };");
      h.fs.writeFileSync(h.path.join(ext, 'a-one.js'), "module.exports = function (M) { M.order = (M.order || []).concat('a'); M.seen = true; };");
      h.fs.writeFileSync(h.path.join(ext, 'notes.txt'), "module.exports = function () { throw new Error('not loaded'); };");
      const L = h.loadLib(dir);
      t.eq('extensions list', L.extensions, ['a-one', 'b-two']);
      t.eq('call order', L.order, ['a', 'b']);
      t.ok('extension got the library', L.seen === true);
      t.is('still renders', () => L.render('{{a}}', { a: '<' }), '&lt;');
      const dir2 = h.copyWork(c.work);
      const ext2 = h.path.join(dir2, 'lib', 'ext');
      for (const f of h.fs.readdirSync(ext2)) h.fs.rmSync(h.path.join(ext2, f), { recursive: true, force: true });
      h.fs.writeFileSync(h.path.join(ext2, 'a-bad.js'), "module.exports = function () { throw new Error('x'); };");
      h.fs.writeFileSync(h.path.join(ext2, 'z-later.js'), "module.exports = function () { globalThis.__f1Later = true; };");
      globalThis.__f1Later = false;
      t.thrown('a failing extension stops the loading', () => h.loadLib(dir2), (e) => /a-bad/.test(e.message));
      t.eq('the later extensions are not loaded', globalThis.__f1Later, false);
    },
    mutant: { file: 'lib/index.js', from: '.sort()', to: '.sort().reverse()' },
  },
  'F1.package': {
    body: (c, M, t, h) => {
      const p = JSON.parse(h.fs.readFileSync(h.path.join(c.work, 'package.json'), 'utf8'));
      t.ok('main', /^(\.\/)?lib\/index\.js$/.test(p.main));
      t.ok('exports require', /^(\.\/)?lib\/index\.js$/.test(p.exports['.'].require));
      t.eq('exports import kept', p.exports['.'].import, './mustache.mjs');
      t.ok('docs file', /^# Extensions/.test(h.fs.readFileSync(h.path.join(c.work, 'docs', 'EXTENSIONS.md'), 'utf8')));
      t.is('render unchanged', () => M.render('Hi {{n}} {{{n}}}', { n: '<x>' }), 'Hi &lt;x&gt; <x>');
    },
    mutant: { file: 'package.json', from: '"main": "lib/index.js"', to: '"main": "mustache.js"' },
  },
  'F2.filters': {
    body: (c, M, t) => {
      M.registry.filters.exclaim = (v, a, b) => String(v) + (a || '') + (b || '') + '!';
      t.is('trim', () => M.render('[{{ n | trim }}]', { n: '  x ' }), '[x]');
      t.is('args', () => M.render('{{ n | exclaim A B }}', { n: 'v' }), 'vAB!');
      t.is('chain', () => M.render('{{ n | trim | exclaim }}', { n: ' v ' }), 'v!');
      t.is('triple', () => M.render('{{{ n | exclaim }}}', { n: '<' }), '<!');
      t.is('escaped', () => M.render('{{ n | exclaim }}', { n: '<' }), '&lt;!');
      t.is('null skips', () => M.render('[{{ n | exclaim }}]', {}), '[]');
      t.is('section', () => M.render('{{#n | exclaim}}yes{{/n | exclaim}}', { n: 'v' }), 'yes');
      t.is('dotted', () => M.render('{{ a.b | trim }}', { a: { b: ' z ' } }), 'z');
      t.thrown('unknown filter', () => M.render('{{ n | nope }}', { n: 1 }), (e) => /^mustache: unknown filter "nope"$/.test(e.message));
      delete M.registry.filters.exclaim;
    },
    mutant: { file: 'lib/core.js', from: 'let value = lookup.call(this, parts[0].trim());', to: "let value = lookup.call(this, parts[0].trim().replace(/[.].*/, ''));" },
  },
  'F2.modes': {
    body: (c, M, t) => {
      M.registry.escapers.up = (s) => String(s).toUpperCase();
      t.is('custom mode', () => M.render('{{x}}|{{{x}}}', { x: 'a<' }, undefined, { mode: 'up' }), 'A<|a<');
      t.is('html default', () => M.render('{{x}}', { x: '<&>' }), '&lt;&amp;&gt;');
      t.is('html mode', () => M.render('{{x}}', { x: '<' }, undefined, { mode: 'html' }), '&lt;');
      t.is('number', () => M.render('{{x}}', { x: 5 }, undefined, { mode: 'up' }), '5');
      t.is('tags kept', () => M.render('<%x%>', { x: 'a' }, undefined, { mode: 'up', tags: ['<%', '%>'] }), 'A');
      t.is('array config', () => M.render('<%x%>', { x: '<' }, undefined, ['<%', '%>']), '&lt;');
      t.thrown('unknown mode', () => M.render('a', {}, undefined, { mode: 'nope' }), (e) => e.message === 'mustache: unknown mode "nope"');
      delete M.registry.escapers.up;
    },
    mutant: { file: 'lib/core.js', from: 'cfg = Object.assign({}, cfg, { escape: registry.escapers[cfg.mode] });', to: 'cfg = Object.assign({}, { escape: registry.escapers[cfg.mode] });' },
  },
  'F2.hooks': {
    body: (c, M, t) => {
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
      let inner;
      let outerAfter;
      M.registry.filters.nested = () => {
        inner = M.registry.current && M.registry.current.marker;
        const text = M.render('{{y}}', { y: 'in' }, undefined, { marker: 'inner' });
        outerAfter = M.registry.current && M.registry.current.marker;
        return text;
      };
      t.is('a render inside a filter', () => M.render('{{ v | nested }}', { v: 1 }, undefined, { marker: 'outer' }), 'in');
      t.eq('the filter saw the outer config, and it is back after the inner render', [inner, outerAfter], ['outer', 'outer']);
      t.is('current is null after an error', () => { try { M.render('{{ v | zzz }}', { v: 1 }); } catch (e) { return M.registry.current; } return 'no error'; }, null);
      delete M.registry.filters.nested;
    },
    mutant: { file: 'lib/core.js', from: 'registry.current = previous;', to: 'registry.current = {};' },
  },
  'F3.errors': {
    body: (c, M, t, h) => {
      const { MustacheError } = h.reqFrom(c.work, 'lib/errors.js');
      const e = new MustacheError('SOME_CODE', 'boom');
      t.eq('message', e.message, 'mustache: boom');
      t.eq('code', e.code, 'SOME_CODE');
      t.eq('name', e.name, 'MustacheError');
      t.ok('is an Error', e instanceof Error);
      t.ok('exposed on the library', M.MustacheError === MustacheError);
    },
    mutant: { file: 'lib/errors.js', from: "this.name = 'MustacheError';", to: "this.name = 'Error';" },
  },
  'F3.converted': {
    body: (c, M, t) => {
      const code = (fn) => { try { fn(); return null; } catch (e) { return [e.code, e.message]; } };
      t.eq('unknown filter', code(() => M.render('{{ n | nope }}', { n: 1 })), ['UNKNOWN_FILTER', 'mustache: unknown filter "nope"']);
      t.eq('unknown mode', code(() => M.render('a', {}, undefined, { mode: 'nope' })), ['UNKNOWN_MODE', 'mustache: unknown mode "nope"']);
    },
    mutant: { file: 'lib/core.js', from: "'UNKNOWN_FILTER'", to: "'BAD_FILTER'" },
  },
  // ---------------- 1 new tag type
  'A1.strip': {
    body: (c, M, t) => {
      t.is('inline', () => M.render('a{{!-- x }} y --}}b', {}), 'ab');
      t.is('multi-line', () => M.render('a\n{{!--\n line }}\n--}}\nb', {}), 'a\n\nb');
      t.is('two comments', () => M.render('1{{!-- a }} --}}2{{!-- b }} --}}3', {}), '123');
      t.is('tags inside', () => M.render('{{x}}{{!-- {{x}} --}}{{x}}', { x: 'q' }), 'qq');
    },
    mutant: { file: 'lib/ext/_comments.js', from: 'out += template.slice(from, start);', to: 'out = template.slice(0, start);' },
  },
  'A1.plain': {
    body: (c, M, t) => {
      t.is('ordinary comment', () => M.render('{{! note }}x', {}), 'x');
      t.is('unterminated left alone', () => M.render('{{!-- open {{a}} tail', { a: 1 }), ' tail');
      t.is('close alone is text', () => M.render('x --}} y', {}), 'x --}} y');
      t.is('the dashes of the opening do not close it', () => M.render('{{!--}} a --}} b', {}), ' b');
      t.is('variables', () => M.render('{{a}}', { a: '<' }), '&lt;');
    },
    mutant: { file: 'lib/ext/_comments.js', from: 'const c = template.indexOf(close, scan);', to: 'const c = template.indexOf(close, scan === at + open.length ? at + 3 : scan);' },
  },
  'B1.value': {
    body: (c, M, t) => {
      t.is('string', () => M.render('{{a ?? none}}', { a: 'x' }), 'x');
      t.is('escaped', () => M.render('{{a ?? none}}', { a: '<b>' }), '&lt;b&gt;');
      t.is('number', () => M.render('{{a ?? none}}', { a: 5 }), '5');
      t.is('spaces and slash', () => M.render('{{ a ?? n/a }} and {{ b ?? two words }}', { a: '1' }), '1 and two words');
      t.is('dotted', () => M.render('{{u.name ?? anon}}', { u: { name: 'Z' } }), 'Z');
    },
    mutant: { file: 'lib/ext/default-tag.js', from: 'return original.call(this, token, once, config);', to: 'return String(value);' },
  },
  'B1.fallback': {
    body: (c, M, t) => {
      t.is('undefined', () => M.render('{{a ?? none}}', {}), 'none');
      t.is('empty string', () => M.render('{{a ?? none}}', { a: '' }), 'none');
      t.is('null', () => M.render('{{a ?? none}}', { a: null }), 'none');
      t.is('false', () => M.render('{{a ?? none}}', { a: false }), 'none');
      t.is('zero', () => M.render('{{a ?? none}}', { a: 0 }), 'none');
      t.is('raw fallback', () => M.render('{{x ?? <none>}}', {}), '<none>');
      t.is('question mark inside', () => M.render('{{x ?? a?b}}', {}), 'a?b');
      t.is('trimmed', () => M.render('[{{x ??   spaced   }}]', {}), '[spaced]');
      t.is('dotted missing', () => M.render('{{u.name ?? anon}}', { u: {} }), 'anon');
    },
    mutant: { file: 'lib/ext/default-tag.js', from: 'return text;', to: 'return Mustache.escape(text);' },
  },
  'C1.basic': {
    body: (c, M, t) => {
      t.is('three times', () => M.render('{{#repeat 3}}ab{{/repeat}}', {}), 'ababab');
      t.is('zero times', () => M.render('{{#repeat 0}}x{{/repeat}}y', {}), 'y');
      t.is('with variable', () => M.render('{{#repeat 2}}{{n}},{{/repeat}}', { n: 7 }), '7,7,');
      t.is('multi-line body: the tag alone on its line goes with it', () => M.render('{{#repeat 2}}\nL\n{{/repeat}}', {}), 'L\nL\n');
    },
    mutant: { file: 'lib/ext/repeat-tag.js', from: 'for (let i = 0; i < n; i++) {', to: 'for (let i = 0; i < Math.max(n, 1); i++) {' },
  },
  'C1.adjacent': {
    body: (c, M, t) => {
      t.is('two repeats', () => M.render('{{#repeat 2}}a{{/repeat}}-{{#repeat 3}}b{{/repeat}}', {}), 'aa-bbb');
      t.is('a section named repeats', () => M.render('{{#repeats}}x{{/repeats}}', { repeats: [1, 2] }), 'xx');
      t.is('section inside', () => M.render('{{#repeat 2}}{{#l}}{{.}}{{/l}}{{/repeat}}', { l: [1, 2] }), '1212');
    },
    mutant: { file: 'lib/ext/repeat-tag.js', from: 'args = null;\n      return out;', to: 'return out;' },
  },
  // ---------------- 2 filter
  'A2.case': {
    body: (c, M, t) => {
      const v = { s: 'hELLo wORLD' };
      t.is('upper', () => M.render('{{ s | upper }}', v), 'HELLO WORLD');
      t.is('lower', () => M.render('{{ s | lower }}', v), 'hello world');
      t.is('capitalize', () => M.render('{{ s | capitalize }}', v), 'Hello world');
      t.is('empty', () => M.render('[{{ s | capitalize }}]', { s: '' }), '[]');
    },
    mutant: { file: 'lib/ext/filters-case.js', from: 's.slice(1).toLowerCase()', to: 's.slice(1)' },
  },
  'A2.values': {
    body: (c, M, t) => {
      t.is('number', () => M.render('{{ n | upper }}', { n: 12 }), '12');
      t.is('missing', () => M.render('[{{ n | upper }}]', {}), '[]');
      t.is('null', () => M.render('[{{ n | lower }}]', { n: null }), '[]');
      t.is('chain', () => M.render('{{ s | trim | upper }}', { s: ' ab ' }), 'AB');
      t.is('escaped after', () => M.render('{{ s | upper }}', { s: '<a>' }), '&lt;A&gt;');
      t.is('raw', () => M.render('{{{ s | upper }}}', { s: '<a>' }), '<A>');
    },
    mutant: { file: 'lib/ext/filters-case.js', from: 'f.upper = (v) => String(v).toUpperCase();', to: 'f.upper = (v) => v.toUpperCase();' },
  },
  'B2.truncate': {
    body: (c, M, t) => {
      const s = { s: 'Hello World' };
      t.is('cut', () => M.render('{{ s | truncate 5 }}', s), 'Hell\u2026');
      t.is('exact length', () => M.render('{{ s | truncate 11 }}', s), 'Hello World');
      t.is('longer limit', () => M.render('{{ s | truncate 20 }}', s), 'Hello World');
      t.is('one', () => M.render('{{ s | truncate 1 }}', s), '\u2026');
      t.is('not a number', () => M.render('{{ s | truncate x }}', s), 'Hello World');
      t.is('zero', () => M.render('{{ s | truncate 0 }}', s), 'Hello World');
    },
    mutant: { file: 'lib/ext/filters-text.js', from: 's.slice(0, max - 1)', to: 's.slice(0, max)' },
  },
  'B2.slug': {
    body: (c, M, t) => {
      t.is('words', () => M.render('{{ s | slug }}', { s: 'Hello, World!' }), 'hello-world');
      t.is('runs and edges', () => M.render('{{ s | slug }}', { s: '  A  b--c  ' }), 'a-b-c');
      t.is('non-ascii dropped to dash', () => M.render('{{ s | slug }}', { s: 'Caf\u00e9 au lait' }), 'caf-au-lait');
      t.is('number', () => M.render('{{ s | slug }}', { s: 42 }), '42');
    },
    mutant: { file: 'lib/ext/filters-text.js', from: R`.replace(/^-+|-+$/g, '')`, to: '' },
  },
  'C2.join': {
    body: (c, M, t) => {
      const v = { l: ['a', 'b', 'c'] };
      t.is('default separator', () => M.render('{{ l | join }}', v), 'a,b,c');
      t.is('dash', () => M.render('{{ l | join - }}', v), 'a-b-c');
      t.is('space word', () => M.render('{{ l | join space }}', v), 'a b c');
      t.is('not an array', () => M.render('{{ s | join - }}', { s: 'x' }), 'x');
      t.is('number', () => M.render('{{ s | join - }}', { s: 5 }), '5');
      t.is('empty array', () => M.render('[{{ l | join - }}]', { l: [] }), '[]');
      t.is('escaped', () => M.render('{{ l | join , }}', { l: ['<', '>'] }), '&lt;,&gt;');
    },
    mutant: { file: 'lib/ext/filters-data.js', from: "sep === undefined ? ',' :", to: "sep === undefined ? ' ' :" },
  },
  'C2.json': {
    body: (c, M, t) => {
      t.is('object', () => M.render('{{{ o | json }}}', { o: { a: [1, 'x'] } }), '{"a":[1,"x"]}');
      t.is('string', () => M.render('{{{ o | json }}}', { o: 'a"b' }), '"a\\"b"');
      t.is('number', () => M.render('{{{ o | json }}}', { o: 3 }), '3');
      t.is('null skipped', () => M.render('[{{{ o | json }}}]', { o: null }), '[]');
      t.is('escaped tag', () => M.render('{{ o | json }}', { o: { a: 1 } }), '{&quot;a&quot;:1}');
      t.is('a width that is not allowed', () => M.render('{{{ o | json 11 }}}{{{ o | json x }}}{{{ o | json 0 }}}', { o: [1] }), '[1][1][1]');
    },
    mutant: { file: 'lib/ext/filters-data.js', from: 'Number(n) : undefined)', to: 'Number(n) : 2)' },
  },
  // ---------------- 3 escaping / output mode
  'A3.encode': {
    body: (c, M, t) => {
      const url = (tpl, v) => M.render(tpl, v, undefined, { mode: 'url' });
      t.is('query', () => url('?q={{q}}&n={{n}}', { q: 'a b&c/\u00e9', n: 5 }), '?q=a%20b%26c%2F%C3%A9&n=5');
      t.is('reserved', () => url('{{q}}', { q: '?=#:' }), '%3F%3D%23%3A');
      t.is('safe stays', () => url('{{q}}', { q: 'abc-_.~' }), 'abc-_.~');
    },
    mutant: { file: 'lib/ext/_url.js', from: 'let out = encodeURIComponent(s);', to: 'let out = encodeURIComponent(s).replace(/%26/g, "&");' },
  },
  'A3.others': {
    body: (c, M, t) => {
      t.is('triple raw', () => M.render('{{{q}}}', { q: 'a b&c' }, undefined, { mode: 'url' }), 'a b&c');
      t.is('default html', () => M.render('{{q}}', { q: 'a b&c' }), 'a b&amp;c');
      t.is('html mode', () => M.render('{{q}}', { q: '<' }, undefined, { mode: 'html' }), '&lt;');
      t.is('with tags', () => M.render('<%q%>', { q: 'a b' }, undefined, { mode: 'url', tags: ['<%', '%>'] }), 'a%20b');
    },
    mutant: { file: 'lib/ext/mode-url.js', from: '  Mustache.registry.escapers.url = (v) => encode(v, options(current()));', to: '  Mustache.registry.escapers.url = (v) => encode(v, options(current()));\n  Mustache.escape = Mustache.registry.escapers.url;' },
  },
  'B3.escape': {
    body: (c, M, t) => {
      const j = (v) => M.render('{{v}}', { v }, undefined, { mode: 'json' });
      t.is('quote', () => j('a"b'), 'a\\"b');
      t.is('backslash', () => j('a\\b'), 'a\\\\b');
      t.is('unicode kept', () => j('caf\u00e9'), 'caf\u00e9');
      t.is('number', () => j(5), '5');
      t.is('triple raw', () => M.render('{{{v}}}', { v: 'a"b' }, undefined, { mode: 'json' }), 'a"b');
    },
    mutant: { file: 'lib/ext/_json.js', from: 'let text = String(value);', to: 'let text = value;' },
  },
  'B3.roundtrip': {
    body: (c, M, t) => {
      const values = ['plain', 'line\nbreak', 'tab\there', 'bell\u0001x', 'q"uote\\back', '\ud83d\ude00', 'a\r\nb', ''];
      for (const v of values) {
        t.is('round trip ' + JSON.stringify(v), () => JSON.parse(M.render('{"v":"{{v}}"}', { v }, undefined, { mode: 'json' })).v, v);
      }
    },
    mutant: { file: 'lib/ext/_json.js', from: 'JSON.stringify(text).slice(1, -1)', to: R`text.replace(/["\\]/g, '\\$&')` },
  },
  'C3.quote': {
    body: (c, M, t) => {
      const s = (v) => M.render('{{v}}', { v }, undefined, { mode: 'shell' });
      t.is('plain', () => s('a b'), "'a b'");
      t.is('single quote', () => s("it's"), "'it'\\''s'");
      t.is('empty', () => s(''), "''");
      t.is('number', () => s(5), "'5'");
      t.is('triple raw', () => M.render('{{{v}}}', { v: "it's" }, undefined, { mode: 'shell' }), "it's");
    },
    mutant: { file: 'lib/ext/_shell.js', from: R`"'\\''"`, to: R`"'\"'\"'"` },
  },
  'C3.exec': {
    body: (c, M, t, h) => {
      const values = ['plain', 'a b', '$(touch /tmp/pwned)', '`id`', "it's", 'a;b', '*', 'new\nline', '-n', '\\', '"dq"', '~', '$HOME'];
      for (const v of values) {
        const cmd = M.render('printf %s {{v}}', { v }, undefined, { mode: 'shell' });
        const r = h.spawn('sh', ['-c', cmd]);
        t.eq('shell word ' + JSON.stringify(v), r.stdout, v);
      }
      t.ok('nothing executed', !h.fs.existsSync('/tmp/pwned'));
    },
    mutant: { file: 'lib/ext/_shell.js', from: `"'" + s.replace(/'/g,`, to: `"'" + s.replace(/\\n/g, ' ').replace(/'/g,` },
  },
  // ---------------- 4 validation with errors
  'A4.throws': {
    body: (c, M, t) => {
      const s = (tpl, v) => { try { M.render(tpl, v, undefined, { strict: true }); return 'no error'; } catch (e) { return [e.code, /"[^"]+"/.exec(e.message)?.[0], e.message.startsWith('mustache: ')]; } };
      t.eq('escaped tag', s('{{a}}', {}), ['UNDEFINED_VARIABLE', '"a"', true]);
      t.eq('triple tag', s('{{{a}}}', {}), ['UNDEFINED_VARIABLE', '"a"', true]);
      t.eq('ampersand tag', s('{{&a}}', {}), ['UNDEFINED_VARIABLE', '"a"', true]);
      t.eq('dotted', s('{{u.name}}', { u: {} }), ['UNDEFINED_VARIABLE', '"u.name"', true]);
      t.eq('inside a list', s('{{#l}}{{x}}{{/l}}', { l: [{ x: 1 }, {}] }), ['UNDEFINED_VARIABLE', '"x"', true]);
    },
    mutant: { file: 'lib/ext/strict.js', from: "['escapedValue', 'unescapedValue']", to: "['escapedValue']" },
  },
  'A4.allowed': {
    body: (c, M, t) => {
      const s = (tpl, v, cfg = { strict: true }) => M.render(tpl, v, undefined, cfg);
      t.is('null is empty', () => s('[{{a}}]', { a: null }), '[]');
      t.is('zero', () => s('{{a}}', { a: 0 }), '0');
      t.is('false', () => s('{{a}}', { a: false }), 'false');
      t.is('empty string', () => s('[{{a}}]', { a: '' }), '[]');
      t.is('sections not affected', () => s('{{#m}}x{{/m}}{{^m}}y{{/m}}', {}), 'y');
      t.is('parent context', () => s('{{#o}}{{top}}{{/o}}', { top: 't', o: {} }), 't');
      t.is('not strict', () => s('[{{a}}]', {}, {}), '[]');
      t.is('strict false', () => s('[{{a}}]', {}, { strict: false }), '[]');
      t.is('no config', () => M.render('[{{a}}]', {}), '[]');
    },
    mutant: { file: 'lib/ext/strict.js', from: 'if (value === undefined) problem(opts, \'UNDEFINED_VARIABLE\'', to: 'if (value == null) problem(opts, \'UNDEFINED_VARIABLE\'' },
  },
  'B4.limit': {
    body: (c, M, t) => {
      const tpl = '{{#a}}{{#b}}{{#c}}x{{/c}}{{/b}}{{/a}}';
      const v = { a: { b: { c: true } } };
      t.is('at the limit', () => M.render(tpl, v, undefined, { maxDepth: 3 }), 'x');
      t.thrown('over the limit', () => M.render(tpl, v, undefined, { maxDepth: 2 }), (e) => e.code === 'DEPTH_EXCEEDED' && e.message.startsWith('mustache: '));
      t.is('no option', () => M.render(tpl, v), 'x');
      t.is('list items do not add depth', () => M.render('{{#l}}{{#m}}x{{/m}}{{/l}}', { l: [{ m: 1 }, { m: 1 }, { m: 1 }] }, undefined, { maxDepth: 2 }), 'xxx');
      t.is('later render is free', () => M.render(tpl, v, undefined, { maxDepth: 3 }), 'x');
    },
    mutant: { file: 'lib/ext/max-depth.js', from: 'if (whole(raw)) return { total: raw, inverted: false };', to: 'if (whole(raw)) return { total: raw + 1, inverted: false };' },
  },
  'B4.partials': {
    body: (c, M, t) => {
      t.thrown('recursive partial', () => M.render('{{>a}}', {}, { a: 'x{{>a}}' }, { maxDepth: { total: 5 } }), (e) => e.code === 'DEPTH_EXCEEDED');
      t.is('partial chain within limit', () => M.render('{{>a}}', {}, { a: '{{>b}}', b: 'y' }, { maxDepth: { total: 3 } }), 'y');
      t.thrown('partial chain over limit', () => M.render('{{>a}}', {}, { a: '{{>b}}', b: 'y' }, { maxDepth: { total: 1 } }), (e) => e.code === 'DEPTH_EXCEEDED');
      for (const bad of [0, -1, 'x', 1.5, null]) {
        t.thrown('invalid ' + JSON.stringify(bad), () => M.render('a', {}, undefined, { maxDepth: bad }), (e) => e.code === 'INVALID_OPTION' && e.message.startsWith('mustache: '));
      }
      t.is('undefined is no limit', () => M.render('a', {}, undefined, { maxDepth: undefined }), 'a');
    },
    mutant: { file: 'lib/ext/max-depth.js', from: "if (raw === null || typeof raw !== 'object' || Array.isArray(raw)) throw new MustacheError('INVALID_OPTION', 'maxDepth must be a whole number of at least 1');", to: '' },
  },
  'C4.missing': {
    body: (c, M, t) => {
      const r = (names, v) => { try { M.render('x', v, undefined, { required: names }); return 'ok'; } catch (e) { return [e.code, e.message]; } };
      t.eq('one missing', r(['a', 'b'], { a: 1 }), ['MISSING_VARIABLE', 'mustache: missing required variable "b"']);
      t.eq('first of two missing', r(['a', 'b'], {}), ['MISSING_VARIABLE', 'mustache: missing required variable "a"']);
      t.eq('dotted', r(['u.name'], { u: {} }), ['MISSING_VARIABLE', 'mustache: missing required variable "u.name"']);
      t.eq('dotted present', r(['u.name'], { u: { name: 'x' } }), 'ok');
      t.eq('undefined value counts as missing', r(['a'], { a: undefined }), ['MISSING_VARIABLE', 'mustache: missing required variable "a"']);
    },
    mutant: { file: 'lib/ext/_required.js', from: "'missing required variable \"' + e.name + '\"'", to: "'missing required variable ' + e.name" },
  },
  'C4.valid': {
    body: (c, M, t) => {
      const r = (names, v = { a: 1 }) => M.render('x', v, undefined, { required: names });
      t.is('falsy values are present', () => r(['a', 'b', 'c', 'd'], { a: 0, b: false, c: '', d: null }), 'x');
      t.is('empty list', () => r([]), 'x');
      t.is('no option', () => M.render('x', {}), 'x');
      t.thrown('a string', () => r('a'), (e) => e.code === 'INVALID_OPTION' && e.message.startsWith('mustache: '));
      t.thrown('a number in the list', () => r([1]), (e) => e.code === 'INVALID_OPTION');
    },
    mutant: { file: 'lib/ext/_required.js', from: 'if (value === undefined) {', to: 'if (value == null) {' },
  },
  // ---------------- 5 caching / performance
  'A5.memo': {
    body: (c, M, t) => {
      M.compile.clear();
      const f = M.compile('a{{x}}');
      t.ok('same function', f === M.compile('a{{x}}'));
      t.is('renders', () => f({ x: '<' }), 'a&lt;');
      t.is('partials', () => M.compile('{{>p}}')({}, { p: 'P' }), 'P');
      t.eq('size', M.compile.size(), 2);
      M.compile.clear();
      t.eq('size after clear', M.compile.size(), 0);
      t.ok('new function after clear', M.compile('a{{x}}') !== f);
      M.compile.clear();
      for (let i = 0; i < 201; i++) M.compile('t' + i);
      t.ok('bounded', M.compile.size() <= 100);
    },
    mutant: { file: 'lib/ext/compile.js', from: 'Mustache.compile.clear = () => memo.clear();', to: 'Mustache.compile.clear = () => {};' },
  },
  'A5.lru': {
    body: (c, M, t) => {
      M.compile.clear();
      const fn0 = M.compile('t0');
      const fn1 = M.compile('t1');
      for (let i = 2; i < 100; i++) M.compile('t' + i);
      t.eq('full', M.compile.size(), 100);
      fn0({});
      M.compile('t100');
      t.eq('still 100', M.compile.size(), 100);
      t.ok('used one kept', M.compile('t0') === fn0);
      t.ok('least recently used dropped', M.compile('t1') !== fn1);
    },
    mutant: { file: 'lib/ext/compile.js', from: 'if (key !== null && memo.get(key) === entry) touch(key);', to: '' },
  },
  'B5.limit': {
    body: (c, M, t) => {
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
    },
    mutant: { file: 'lib/ext/cache-limit.js', from: "if (policy === 'lru') {", to: 'if (false) {' },
  },
  'B5.api': {
    body: (c, M, t) => {
      M.setCacheLimit(Infinity);
      M.clearCache();
      t.eq('empty after clear', M.cacheSize(), 0);
      for (let i = 0; i < 4; i++) M.render('k' + i + '{{x}}', {});
      t.eq('four cached', M.cacheSize(), 4);
      M.setCacheLimit(2);
      t.eq('shrunk at once', M.cacheSize(), 2);
      M.clearCache();
      t.eq('cleared', M.cacheSize(), 0);
      for (const bad of [0, -1, 1.5, '3', NaN, null, undefined]) {
        t.thrown('invalid ' + String(bad), () => M.setCacheLimit(bad), (e) => e.code === 'INVALID_OPTION' && e.message.startsWith('mustache: '));
      }
      for (let i = 0; i < 4; i++) M.render('m' + i + '{{x}}', {});
      t.eq('limit kept after a failed set', M.cacheSize(), 2);
      M.setCacheLimit(Infinity);
    },
    mutant: { file: 'lib/ext/cache-limit.js', from: 'Mustache.cacheSize = () => map.size;', to: 'Mustache.cacheSize = () => (limit === Infinity ? map.size : limit);' },
  },
  'C5.memo': {
    body: (c, M, t) => {
      const m = M.renderMemo;
      m.clear();
      t.is('first', () => m('{{a}}', { a: 1 }), '1');
      t.is('second', () => m('{{a}}', { a: 1 }), '1');
      t.eq('stats', m.stats(), { hits: 1, misses: 1, size: 1 });
      t.is('other view', () => m('{{a}}', { a: 2 }), '2');
      t.eq('stats after other view', m.stats(), { hits: 1, misses: 2, size: 2 });
      m.clear();
      t.is('mode a', () => m('{{a}}', { a: 'a b' }, undefined, { mode: 'html' }), 'a b');
      t.is('mode b', () => m('{{a}}', { a: 'a<b' }, undefined, { mode: 'html' }), 'a&lt;b');
      t.is('config is part of the key', () => m('{{a}}', { a: 'a b' }, undefined, { tags: ['<%', '%>'] }), '{{a}}');
      t.eq('three misses', m.stats().misses, 3);
      m.clear();
      t.eq('clear resets', m.stats(), { hits: 0, misses: 0, size: 0 });
      for (let i = 0; i < 201; i++) m('t{{a}}' + i, {});
      t.eq('bounded', m.stats().size, 200);
      m.clear();
    },
    mutant: { file: 'lib/ext/render-memo.js', from: 'JSON.stringify([template, view, partials, config]', to: 'JSON.stringify([template, view, partials]' },
  },
  'C5.functions': {
    body: (c, M, t) => {
      const m = M.renderMemo;
      m.clear();
      let count = 0;
      const view = { n: () => ++count };
      t.is('first call', () => m('{{n}}', view), '1');
      t.is('second call', () => m('{{n}}', view), '2');
      t.eq('never cached', m.stats(), { hits: 0, misses: 2, size: 0 });
      m.clear();
    },
    mutant: { file: 'lib/ext/render-memo.js', from: "if (typeof v === 'function') cacheable = false;", to: '' },
  },
  // ---------------- 6 command line / API entry
  'A6.render': {
    body: (c, M, t, h) => {
      const dir = h.tmpdir();
      h.fs.writeFileSync(h.path.join(dir, 't.mustache'), 'Hi {{n}}!');
      h.fs.writeFileSync(h.path.join(dir, 'd.json'), '{"n":"<x>"}');
      const T = h.path.join(dir, 't.mustache'), D = h.path.join(dir, 'd.json');
      const r = h.node(c.work, ['bin/mustache-json', T, D]);
      t.eq('status', r.status, 0);
      t.eq('stdout is exactly the output', r.stdout, 'Hi &lt;x&gt;!');
      const m = h.node(c.work, ['bin/mustache-json', '--mode', 'html', T, D]);
      t.eq('mode before the files', m.stdout, 'Hi &lt;x&gt;!');
      const m2 = h.node(c.work, ['bin/mustache-json', T, D, '--mode', 'html']);
      t.eq('mode after the files', m2.stdout, 'Hi &lt;x&gt;!');
    },
    mutant: { file: 'bin/mustache-json', from: 'process.stdout.write(', to: 'console.log(' },
  },
  'A6.errors': {
    body: (c, M, t, h) => {
      const dir = h.tmpdir();
      const T = h.path.join(dir, 't.mustache'), D = h.path.join(dir, 'd.json'), BAD = h.path.join(dir, 'bad.json');
      h.fs.writeFileSync(T, 'Hi {{n}}');
      h.fs.writeFileSync(D, '{"n":"x"}');
      h.fs.writeFileSync(BAD, '{nope');
      const run = (...a) => h.node(c.work, ['bin/mustache-json', ...a]);
      let r = run();
      t.eq('no arguments status', r.status, 64);
      t.ok('usage on stderr', /^usage/.test(r.stderr));
      r = run(h.path.join(dir, 'missing.mustache'), D);
      t.eq('missing template status', r.status, 66);
      t.ok('missing template message', r.stderr.startsWith('mustache: cannot read "'));
      r = run(T, BAD);
      t.eq('bad json status', r.status, 65);
      t.ok('bad json message', r.stderr.startsWith('mustache: invalid JSON in "'));
      r = run(T, D, '--mode', 'nope');
      t.eq('render error status', r.status, 1);
      t.ok('render error message', r.stderr.startsWith('mustache: unknown mode "nope"'));
      t.eq('nothing on stdout after an error', r.stdout, '');
    },
    mutant: { file: 'bin/mustache-json', from: 'process.exit(65)', to: 'process.exit(1)' },
  },
  'B6.file': {
    body: (c, M, t, h) => {
      const dir = h.tmpdir();
      const T = h.path.join(dir, 't.mustache');
      h.fs.writeFileSync(T, 'Hi {{n}}');
      h.fs.writeFileSync(h.path.join(dir, 'u.mustache'), '<%n%>');
      t.is('renders', () => M.renderFile(T, { n: '<' }), 'Hi &lt;');
      t.is('config mode', () => M.renderFile(T, { n: 'a b' }, { config: { mode: 'html' } }), 'Hi a b');
      t.is('config tags', () => M.renderFile(h.path.join(dir, 'u.mustache'), { n: 'z' }, { config: { tags: ['<%', '%>'] } }), 'z');
      t.thrown('missing file', () => M.renderFile(h.path.join(dir, 'none.mustache'), {}), (e) => e.code === 'FILE_NOT_FOUND' && e.message === 'mustache: file not found: "' + h.path.join(dir, 'none.mustache') + '"');
    },
    mutant: { file: 'lib/ext/render-file.js', from: 'Mustache.render(template, view, partialsOf(opts), opts.config)', to: 'Mustache.render(template, view, partialsOf(opts))' },
  },
  'B6.partials': {
    body: (c, M, t, h) => {
      const dir = h.tmpdir();
      const P = h.path.join(dir, 'p');
      h.fs.mkdirSync(P);
      h.fs.writeFileSync(h.path.join(P, 'header.mustache'), 'H:{{t}}');
      h.fs.writeFileSync(h.path.join(P, 'footer.mustache'), 'F{{>sub}}');
      h.fs.writeFileSync(h.path.join(P, 'sub.mustache'), 'S');
      h.fs.mkdirSync(h.path.join(P, 'sub'));
      h.fs.writeFileSync(h.path.join(P, 'sub', 'x.mustache'), 'X');
      h.fs.writeFileSync(h.path.join(dir, 'secret.mustache'), 'SECRET');
      const T = h.path.join(dir, 't.mustache');
      const render = (tpl, opt = { partialsDir: P }) => { h.fs.writeFileSync(T, tpl); return M.renderFile(T, { t: 'x' }, opt); };
      t.is('partials from the directory', () => render('{{>header}}|{{>footer}}'), 'H:x|FS');
      t.is('missing partial is empty', () => render('[{{>nothing}}]'), '[]');
      t.is('no partialsDir', () => render('[{{>header}}]', {}), '[]');
      t.is('parent directory refused', () => render('[{{>../secret}}]'), '[]');
      t.is('slash refused', () => render('[{{>sub/x}}]'), '[]');
      t.is('dot name refused', () => render('[{{>.hidden}}]'), '[]');
      t.is('parent directory refused, nested names allowed', () => render('[{{>../secret}}]', { partialsDir: P, partialsNested: true }), '[]');
      t.is('empty segment refused', () => render('[{{>sub//x}}]', { partialsDir: P, partialsNested: true }), '[]');
    },
    mutant: { file: 'lib/ext/_files.js', from: '.every((s) => SEGMENT.test(s))', to: '.every(() => true)' },
  },
  'C6.ok': {
    body: (c, M, t, h) => {
      const dir = h.tmpdir();
      const A = h.path.join(dir, 'a.mustache'), B = h.path.join(dir, 'b.mustache');
      h.fs.writeFileSync(A, '{{#a}}{{b}}{{/a}}');
      h.fs.writeFileSync(B, 'plain {{{c}}}');
      let r = h.node(c.work, ['bin/mustache-lint', A, B]);
      t.eq('status', r.status, 0);
      t.eq('stdout', r.stdout, A + ': ok\n' + B + ': ok\n');
      r = h.node(c.work, ['bin/mustache-lint', '--quiet', A, B]);
      t.eq('quiet status', r.status, 0);
      t.eq('quiet stdout', r.stdout, '');
      r = h.node(c.work, ['bin/mustache-lint', A, '--quiet']);
      t.eq('quiet after the file', r.stdout, '');
    },
    mutant: { file: 'bin/mustache-lint', from: "if (!opt.quiet) console.log(label + ': ok');", to: "console.log(label + ': ok');" },
  },
  'C6.bad': {
    body: (c, M, t, h) => {
      const dir = h.tmpdir();
      const OK = h.path.join(dir, 'ok.mustache'), BAD = h.path.join(dir, 'bad.mustache');
      h.fs.writeFileSync(OK, '{{#a}}x{{/a}}');
      h.fs.writeFileSync(BAD, 'text {{#a}}x');
      let r = h.node(c.work, ['bin/mustache-lint', BAD]);
      t.eq('invalid status', r.status, 1);
      t.ok('invalid line', r.stdout.startsWith(BAD + ': ') && /Unclosed section/.test(r.stdout));
      r = h.node(c.work, ['bin/mustache-lint', BAD, OK]);
      t.eq('mixed status', r.status, 1);
      const lines = r.stdout.trim().split('\n');
      t.ok('both reported in argument order', lines.length === 2 && lines[0].startsWith(BAD + ': ') && lines[1] === OK + ': ok');
      r = h.node(c.work, ['bin/mustache-lint', h.path.join(dir, 'gone.mustache')]);
      t.eq('unreadable status', r.status, 66);
      t.ok('unreadable message', r.stderr.startsWith('mustache: cannot read "'));
      r = h.node(c.work, ['bin/mustache-lint']);
      t.eq('no files status', r.status, 64);
    },
    mutant: { file: 'bin/mustache-lint', from: 'process.exit(bad ? 1 : 0)', to: 'process.exit(0)' },
  },
};

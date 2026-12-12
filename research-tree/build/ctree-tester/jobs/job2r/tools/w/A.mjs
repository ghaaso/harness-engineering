// The new "works" checks of job two r (second layer of every feature), with the changed version that must fail each.
const R = String.raw;
export const WA = {
  'A1.options': {
    body: (c, M, t) => {
      const o = (comments) => ({ comments });
      const r = (tpl, comments) => M.render(tpl, {}, undefined, o(comments));
      t.is('default keeps the newlines', () => M.render('a\n{{!-- x --}}\nb', {}), 'a\n\nb');
      t.is('standalone line', () => r('a\n  {{!-- x --}}  \nb', { standalone: true }), 'a\nb');
      t.is('standalone, several lines', () => r('a\n{{!--\nx\n--}}\nb', { standalone: true }), 'a\nb');
      t.is('not alone: text before', () => r('a {{!-- x --}}\nb', { standalone: true }), 'a \nb');
      t.is('not alone: text after', () => r('{{!-- x --}} b\nc', { standalone: true }), ' b\nc');
      t.is('alone on the last line', () => r('a\n{{!-- x --}}', { standalone: true }), 'a\n');
      t.is('nested pairs', () => r('{{!-- a {{!-- b --}} c --}}d', { nested: true }), 'd');
      t.is('not nested: the first close ends it', () => r('{{!-- a {{!-- b --}} c --}}d', {}), ' c --}}d');
      t.is('another marker', () => r('{{!## a }} b ##}}c', { marker: '##' }), 'c');
      t.is('marker made of one character', () => r('1{{!= a }} b =}}2', { marker: '=' }), '12');
      t.thrown('unclosed, strict', () => r('a\n{{!-- x', { strict: true }), (e) => e.code === 'UNCLOSED_COMMENT' && e.message === 'mustache: unclosed block comment at line 2');
      t.is('unclosed, not strict', () => r('a{{!-- x}} y', {}), 'a y');
      const bad = (comments) => { try { r('x', comments); return 'no error'; } catch (e) { return [e.code, e.message]; } };
      t.eq('not an object', bad(true), ['INVALID_OPTION', 'mustache: comments must be an object']);
      t.eq('unknown key', bad({ bogus: 1 }), ['INVALID_OPTION', 'mustache: unknown comments option "bogus"']);
      t.eq('not a boolean', bad({ nested: 'yes' }), ['INVALID_OPTION', 'mustache: comments option "nested" must be true or false']);
      t.eq('empty marker', bad({ marker: '' }), ['INVALID_OPTION', 'mustache: invalid comment marker']);
      t.eq('letters are no marker', bad({ marker: 'ab' }), ['INVALID_OPTION', 'mustache: invalid comment marker']);
    },
    mutant: { file: 'lib/ext/_comments.js', from: 'end = nl < 0 ? stop : stop + 1;', to: 'end = stop;' },
  },
  'A1.api': {
    body: (c, M, t) => {
      t.is('strip', () => M.stripBlockComments('a{{!-- x --}}b'), 'ab');
      t.is('strip with tags', () => M.stripBlockComments('<%!-- x --%>y{{!-- z --}}', ['<%', '%>']), 'y{{!-- z --}}');
      t.is('strip with options', () => M.stripBlockComments('{{!-- a {{!-- b --}} c --}}d', undefined, { nested: true }), 'd');
      t.is('unterminated nested opening stays text', () => M.stripBlockComments('{{!-- {{!-- x --}}y', undefined, { nested: true }), '{{!-- y');
      t.thrown('strip checks the options', () => M.stripBlockComments('a', undefined, { nested: 1 }), (e) => e.code === 'INVALID_OPTION');
      t.eq('list', M.blockComments('a\n{{!-- x --}}b{{!--\ny--}}'), [{ text: ' x ', line: 2, start: 2, end: 14 }, { text: '\ny', line: 2, start: 15, end: 26 }]);
      t.eq('list with tags', M.blockComments('<%!--q--%>', ['<%', '%>']), [{ text: 'q', line: 1, start: 0, end: 10 }]);
      t.eq('list is empty without comments', M.blockComments('plain {{x}}'), []);
      t.is('custom delimiters in a render', () => M.render('<%!-- x --%>a{{!-- y --}}', {}, undefined, { tags: ['<%', '%>'] }), 'a{{!-- y --}}');
      t.is('array form of the config', () => M.render('<%!-- x --%>a', {}, undefined, ['<%', '%>']), 'a');
      const partials = { p: 'x{{!-- y }} w --}}z' };
      t.is('partial from an object', () => M.render('{{>p}}', {}, partials), 'xz');
      t.eq('the object itself is unchanged', partials, { p: 'x{{!-- y }} w --}}z' });
      t.is('partial from a function', () => M.render('{{>p}}', {}, (name) => 'q{{!-- ' + name + ' }} --}}'), 'q');
      t.is('partial that is not a string', () => M.render('{{>p}}', {}, { p: null }), '');
    },
    mutant: { file: 'lib/ext/block-comment.js', from: "else if (p && typeof p === 'object')", to: 'else if (false)' },
  },
  'A2.words': {
    body: (c, M, t) => {
      const f = (name, v) => M.render('{{{ v | ' + name + ' }}}', { v });
      t.is('camel', () => f('camel', 'hello big-world_x'), 'helloBigWorldX');
      t.is('camel from capitals', () => f('camel', 'Hello World'), 'helloWorld');
      t.is('camel keeps word borders', () => f('camel', 'helloWorld'), 'helloWorld');
      t.is('camel upper', () => f('camel upper', 'hello big'), 'HelloBig');
      t.is('camel of nothing', () => f('camel', ''), '');
      t.is('snake', () => f('snake', 'HTMLParser v2'), 'html_parser_v_2');
      t.is('snake from camel', () => f('snake', 'helloWorld'), 'hello_world');
      t.is('snake trims separators', () => f('snake', '--a--b--'), 'a_b');
      t.is('kebab', () => f('kebab', 'Hello World 42'), 'hello-world-42');
      t.is('kebab drops non-ASCII letters', () => f('kebab', 'caf\u00e9 au lait'), 'caf-au-lait');
      t.is('constant', () => f('constant', 'helloWorld x'), 'HELLO_WORLD_X');
      t.is('words', () => f('words', 'a--b  c'), 'a b c');
      t.is('title', () => f('title', 'the  lord OF rings'), 'The  Lord Of Rings');
      t.is('title of nothing', () => f('title', ''), '');
      t.eq('Mustache.words', M.words('XMLHttp2Request'), ['XML', 'Http', '2', 'Request']);
      t.eq('Mustache.words of a number', M.words(12), ['12']);
    },
    mutant: { file: 'lib/ext/filters-case-words.js', from: "mode !== 'upper'", to: "mode !== 'never'" },
  },
  'A2.letters': {
    body: (c, M, t) => {
      const f = (name, v) => M.render('{{{ v | ' + name + ' }}}', { v });
      t.is('swap', () => f('swap', 'Hello World 12'), 'hELLO wORLD 12');
      t.is('initials', () => f('initials', 'john ronald-reuel tolkien'), 'JRRT');
      t.is('initials of nothing', () => f('initials', ''), '');
      t.is('initials skip non-ASCII', () => f('initials', '\u00e9lan vital'), 'LV');
      t.is('ucfirst', () => f('ucfirst', 'hELLO'), 'HELLO');
      t.is('ucfirst of nothing', () => f('ucfirst', ''), '');
      t.is('lcfirst', () => f('lcfirst', 'Hello'), 'hello');
      t.is('lcfirst keeps the rest', () => f('lcfirst', 'ABC'), 'aBC');
      t.is('number', () => f('ucfirst', 12), '12');
      t.is('missing', () => M.render('[{{ n | swap }}]', {}), '[]');
      t.is('chain', () => f('title | snake', 'Hello big World'), 'hello_big_world');
      t.is('escaped after', () => M.render('{{ s | swap }}', { s: '<a>' }), '&lt;A&gt;');
      t.is('as a section', () => M.render('{{#s | lcfirst}}[{{.}}]{{/s | lcfirst}}', { s: 'ABC' }), '[aBC]');
      for (const name of ['title', 'camel', 'snake', 'kebab', 'constant', 'swap', 'initials', 'ucfirst', 'lcfirst', 'words', 'upper', 'lower', 'capitalize']) {
        t.ok('listed ' + name, M.registry.filterNames().includes(name));
      }
      const cases = [['hello', 'lower'], ['HELLO', 'upper'], ['helloWorld', 'camel'], ['helloWorld2', 'camel'], ['HelloWorld', 'pascal'], ['hello_world', 'snake'], ['hello-world', 'kebab'],
        ['HELLO_WORLD', 'constant'], ['Hello World', 'title'], ['Hello world', 'mixed'], ['Hello', 'mixed'], ['HTML', 'upper'], ['hello world', 'lower'], ['HELLO WORLD', 'upper'], ['a1', 'lower'], ['123', 'none'], ['', 'none'], ['helloW', 'mixed']];
      for (const [text, style] of cases) t.eq('caseOf ' + JSON.stringify(text), M.caseOf(text), style);
      t.eq('caseOf of a number', M.caseOf(42), 'none');
      t.is('the caseof filter', () => f('caseof', 'helloWorld'), 'camel');
      t.is('the filter of a number', () => f('caseof', 7), 'none');
    },
    mutant: { file: 'lib/ext/filters-case-words.js', from: "f.initials = (v) => words(v).map((w) => w.charAt(0).toUpperCase()).join('');", to: "f.initials = (v) => words(v).map((w) => w.charAt(0)).join('');" },
  },
  'A3.options': {
    body: (c, M, t) => {
      const u = (tpl, v, urlOptions) => M.render(tpl, v, undefined, { mode: 'url', urlOptions });
      t.is('plus for spaces', () => u('{{q}}', { q: 'a b+c' }, { space: 'plus' }), 'a+b%2Bc');
      t.is('percent is the default', () => u('{{q}}', { q: 'a b' }, { space: 'percent' }), 'a%20b');
      t.is('keep a slash', () => u('{{q}}', { q: 'a/b c' }, { keep: '/' }), 'a/b%20c');
      t.is('keep two characters', () => u('{{q}}', { q: 'a:/b?c' }, { keep: ':/' }), 'a:/b%3Fc');
      t.is('strict', () => u('{{q}}', { q: "it's (x)!*" }, { strict: true }), 'it%27s%20%28x%29%21%2A');
      t.is('strict and keep', () => u('{{q}}', { q: 'a!' }, { strict: true, keep: '!' }), 'a!');
      t.is('lone surrogate', () => u('{{q}}', { q: '\ud800x' }), '%EF%BF%BDx');
      t.is('array value', () => u('{{q}}', { q: ['a b', 'c'] }), 'a%20b%2Cc');
      t.is('boolean value', () => u('{{q}}', { q: true }), 'true');
      const bad = (urlOptions, mode = 'url') => { try { M.render('x', {}, undefined, { mode, urlOptions }); return 'no error'; } catch (e) { return [e.code, e.message]; } };
      t.eq('unknown key', bad({ x: 1 }), ['INVALID_OPTION', 'mustache: unknown url option "x"']);
      t.eq('bad space', bad({ space: 'both' }), ['INVALID_OPTION', 'mustache: url option "space" must be "percent" or "plus"']);
      t.eq('keep not a string', bad({ keep: 5 }), ['INVALID_OPTION', 'mustache: url option "keep" must be a string']);
      t.eq('keep a letter', bad({ keep: 'a' }), ['INVALID_OPTION', 'mustache: invalid url keep character "a"']);
      t.eq('bad strict', bad({ strict: 1 }), ['INVALID_OPTION', 'mustache: url option "strict" must be true or false']);
      t.eq('not an object', bad('x'), ['INVALID_OPTION', 'mustache: urlOptions must be an object']);
      t.eq('ignored in another mode', bad({ x: 1 }, 'html'), 'no error');
    },
    mutant: { file: 'lib/ext/_url.js', from: 'for (const ch of new Set(opts.keep)) out = out.split(base(ch)).join(ch);', to: '' },
  },
  'A3.helpers': {
    body: (c, M, t) => {
      t.is('encode', () => M.url.encode('a b', { space: 'plus' }), 'a+b');
      t.thrown('encode checks the options', () => M.url.encode('a', { x: 1 }), (e) => e.code === 'INVALID_OPTION');
      t.is('decode', () => M.url.decode('a%20b+c'), 'a b+c');
      t.is('decode with plus', () => M.url.decode('a%20b+c', { space: 'plus' }), 'a b c');
      t.is('decode of bad text', () => M.url.decode('%E0%A4%A'), '%E0%A4%A');
      t.is('urlencode', () => M.render('{{{ s | urlencode }}}', { s: 'a b/c' }), 'a%20b%2Fc');
      t.is('urlencode plus strict', () => M.render("{{{ s | urlencode plus strict }}}", { s: "a b'" }), 'a+b%27');
      t.is('urldecode', () => M.render('{{{ s | urldecode }}}', { s: 'a%2Fb' }), 'a/b');
      t.is('urldecode plus', () => M.render('{{{ s | urldecode plus }}}', { s: 'a+b' }), 'a b');
      t.is('urldecode of bad text', () => M.render('{{{ s | urldecode }}}', { s: '100%' }), '100%');
      const p = { a: 1, b: ['x y', 'z'], c: null, d: undefined, 'e f': 'g;h' };
      t.is('qs', () => M.render('{{{ p | qs }}}', { p }), 'a=1&b=x%20y&b=z&e%20f=g%3Bh');
      t.is('qs of a string', () => M.render('{{{ p | qs }}}', { p: 'str' }), 'str');
      t.is('qs of an array', () => M.render('{{{ p | qs }}}', { p: [1, 2] }), '1,2');
      t.is('qs of nothing', () => M.render('[{{{ p | qs }}}]', {}), '[]');
      const q = (s, o) => JSON.parse(JSON.stringify(M.url.parse(s, o)));
      t.eq('parse', q('?a=1&b=x%20y&b=z&c&d=&&e=%2B+'), { a: '1', b: ['x y', 'z'], c: '', d: '', e: '++' });
      t.eq('parse with plus', q('e=%2B+', { space: 'plus' }), { e: '+ ' });
      t.eq('a key three times', q('k=1&k=2&k=3'), { k: ['1', '2', '3'] });
      t.eq('a key with = in the value', q('k=a=b'), { k: 'a=b' });
      t.eq('an encoded key', q('a%20b=1'), { 'a b': '1' });
      t.eq('nothing to parse', [q(''), q('?'), q('&&')], [{}, {}, {}]);
      t.thrown('parse checks the options', () => M.url.parse('a=1', { x: 1 }), (e) => e.code === 'INVALID_OPTION');
      t.is('qsparse feeds a section', () => M.render('{{#q | qsparse}}{{a}}-{{b}}{{/q | qsparse}}', { q: 'a=1&b=2' }), '1-2');
      t.is('qsparse plus', () => M.render('{{#q | qsparse plus}}{{{a}}}{{/q | qsparse plus}}', { q: 'a=x+y' }), 'x y');
    },
    mutant: { file: 'lib/ext/mode-url.js', from: 'if (item != null) pairs.push(', to: 'if (true) pairs.push(' },
  },
  'A4.object': {
    body: (c, M, t) => {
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
    },
    mutant: { file: 'lib/ext/_strict.js', from: 'name.startsWith(p.slice(0, -1))', to: 'name.startsWith(p.slice(0, -2))' },
  },
  'A4.report': {
    body: (c, M, t) => {
      const at = (tpl, v = {}, p, strict = true) => { try { M.render(tpl, v, p, { strict }); return 'no error'; } catch (e) { return [e.code, e.line, e.column]; } };
      t.eq('line and column', at('ab\n  {{x}}'), ['UNDEFINED_VARIABLE', 2, 3]);
      t.eq('first line', at('{{x}}'), ['UNDEFINED_VARIABLE', 1, 1]);
      t.eq('inside a section', at('{{#l}}\n{{y}}{{/l}}', { l: [{}] }), ['UNDEFINED_VARIABLE', 2, 1]);
      t.eq('inside a partial: position in the partial', at('{{>p}}', {}, { p: 'a\n{{q}}' }), ['UNDEFINED_VARIABLE', 2, 1]);
      t.eq('section position', at('\n\n x{{#a}}{{/a}}', {}, undefined, { sections: true }), ['UNDEFINED_SECTION', 3, 3]);
      const named = (tpl, v, filters = {}) => {
        Object.assign(M.registry.filters, filters);
        try { M.render(tpl, v, undefined, { strict: true }); return 'no error'; } catch (e) { return e.message; } finally { for (const k of Object.keys(filters)) delete M.registry.filters[k]; }
      };
      t.eq('name without the filters', named('{{ a.b | trim }}', { a: {} }), 'mustache: undefined variable "a.b"');
      t.eq('a filter that gives undefined', named('{{ a | nothing }}', { a: 1 }, { nothing: () => undefined }), 'mustache: undefined variable "a"');
      let n = 0;
      const count = (v) => { n += 1; return v; };
      named('{{ a | count }}{{{ a | count }}}{{& a | count }}', { a: 1 }, { count });
      t.eq('a filter runs once for each variable tag', n, 3);
      n = 0;
      Object.assign(M.registry.filters, { count });
      M.render('{{#a | count}}x{{/a | count}}', { a: 1 }, undefined, { strict: { sections: true } });
      delete M.registry.filters.count;
      t.eq('and once for a section tag', n, 1);
      let calls = 0;
      M.render('{{f}}', { f: () => { calls += 1; return 'v'; } }, undefined, { strict: true });
      t.eq('a view function is called once', calls, 1);
      t.eq('problems in order', M.problems('{{a}}\n{{#b}}{{/b}} {{>p}}', {}), [
        { code: 'UNDEFINED_VARIABLE', name: 'a', line: 1, column: 1 },
        { code: 'UNDEFINED_SECTION', name: 'b', line: 2, column: 1 },
        { code: 'MISSING_PARTIAL', name: 'p', line: 2, column: 14 },
      ]);
      t.eq('problems repeat in lists', M.problems('{{#l}}{{x}}{{/l}}', { l: [{}, {}] }).length, 2);
      t.eq('problems with ignore', M.problems('{{a}}{{b}}', {}, undefined, { strict: { ignore: ['a'] } }).map((p) => p.name), ['b']);
      t.eq('problems of a clean template', M.problems('{{a}}', { a: 1 }), []);
      t.thrown('a normal strict render still throws afterwards', () => M.render('{{a}}', {}, undefined, { strict: true }), (e) => e.code === 'UNDEFINED_VARIABLE');
    },
    mutant: { file: 'lib/ext/strict.js', from: "column: head.length - head.lastIndexOf('\\n') }", to: 'column: head.length }' },
  },
  'A5.stats': {
    body: (c, M, t) => {
      const k = M.compile;
      const wipe = () => { for (const e of k.keys()) k.drop(e.template, e.config); };
      k.setLimit(100);
      wipe();
      k.stats(true);
      k('a'); k('a'); k('b');
      t.eq('counts', k.stats(), { hits: 1, misses: 2, evictions: 0, size: 2 });
      t.eq('reset gives the counts first', k.stats(true), { hits: 1, misses: 2, evictions: 0, size: 2 });
      t.eq('then zero', k.stats(), { hits: 0, misses: 0, evictions: 0, size: 2 });
      t.eq('limit', k.limit(), 100);
      k.setLimit(2);
      k('c');
      t.eq('oldest dropped', k.keys().map((e) => e.template), ['b', 'c']);
      t.eq('one eviction', k.stats().evictions, 1);
      t.ok('has', k.has('b') && !k.has('a'));
      k('d');
      t.ok('has does not count as a use', !k.has('b') && k.has('c') && k.has('d'));
      k.setLimit(1);
      t.eq('lowering drops at once', [k.size(), k.stats().evictions], [1, 3]);
      t.eq('limit after lowering', k.limit(), 1);
      t.ok('drop', k.drop('d') === true && k.drop('d') === false && k.size() === 0);
      t.eq('a drop is no eviction', k.stats().evictions, 3);
      k.setLimit(Infinity);
      t.eq('infinite limit', k.limit(), Infinity);
      for (const bad of [0, -1, 1.5, '3', NaN, null, undefined]) {
        t.thrown('invalid limit ' + String(bad), () => k.setLimit(bad), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: compile limit must be a whole number of at least 1 or Infinity');
      }
      t.eq('limit kept after a failed set', k.limit(), Infinity);
      t.thrown('not a string', () => k(5), (e) => e.code === 'INVALID_TEMPLATE' && e.message === 'mustache: invalid template: expected a string, got number');
      t.thrown('an array', () => k(['x']), (e) => e.message === 'mustache: invalid template: expected a string, got array');
      k.setLimit(100);
      wipe();
      const fns = k.warm(['w1', ['w2', ['<%', '%>']], 'w1']);
      t.ok('warm returns the functions in order', fns.length === 3 && fns[0] === fns[2] && fns[0].template === 'w1' && fns[1].template === 'w2' && Array.isArray(fns[1].config));
      t.ok('and they are kept', k.has('w1') && k.has('w2', ['<%', '%>']));
      t.thrown('warm: not an array', () => k.warm('w'), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: compile.warm needs an array of templates');
      t.thrown('warm: a template that does not parse', () => k.warm(['{{#a}}']), (e) => e.code === 'UNCLOSED_SECTION');
    },
    mutant: { file: 'lib/ext/compile.js', from: 'counts.evictions += 1;', to: '' },
  },
  'A5.config': {
    body: (c, M, t) => {
      const k = M.compile;
      const wipe = () => { for (const e of k.keys()) k.drop(e.template, e.config); };
      k.setLimit(100);
      wipe();
      k.stats(true);
      const a = k('<%x%>', ['<%', '%>']);
      t.is('renders with the tags', () => a({ x: '<' }), '&lt;');
      t.ok('same arguments, same function', k('<%x%>', ['<%', '%>']) === a);
      t.ok('no config is another entry', k('<%x%>') !== a);
      t.ok('the object form is another entry', k('<%x%>', { tags: ['<%', '%>'] }) !== a);
      t.ok('key order matters', k('t', { mode: 'html', tags: ['{{', '}}'] }) !== k('t', { tags: ['{{', '}}'], mode: 'html' }));
      t.eq('template and config on the function', [a.template, a.config], ['<%x%>', ['<%', '%>']]);
      t.is('mode in the config', () => k('{{x}}', { mode: 'url' })({ x: 'a b' }), 'a%20b');
      t.is('partials', () => k('{{>p}}')({}, { p: 'P' }), 'P');
      wipe();
      k.stats(true);
      const escape = (s) => '[' + s + ']';
      const f1 = k('{{x}}', { escape });
      const f2 = k('{{x}}', { escape });
      t.ok('a config with a function is not remembered', f1 !== f2 && k.size() === 0);
      t.is('and works', () => f1({ x: 1 }), '[1]');
      t.is('with the custom escape', () => k('{{x}}', { escape })({ x: 'a' }), '[a]');
      t.eq('both counted as misses', k.stats(), { hits: 0, misses: 3, evictions: 0, size: 0 });
      t.thrown('a template that does not parse', () => k('{{#a}}'), (e) => e.code === 'UNCLOSED_SECTION');
      t.thrown('also with the tags of the config', () => k('<%#a%>', ['<%', '%>']), (e) => e.code === 'UNCLOSED_SECTION');
      t.eq('nothing stored or counted for it', k.stats(), { hits: 0, misses: 3, evictions: 0, size: 0 });
      wipe();
      const x = k('x'); k('y'); k('z', ['{{', '}}']);
      k('x');
      t.eq('order after using the first again', k.keys(), [{ template: 'y', config: undefined }, { template: 'z', config: ['{{', '}}'] }, { template: 'x', config: undefined }]);
      wipe();
    },
    mutant: { file: 'lib/ext/compile.js', from: 'JSON.stringify([template, config], (k, v) => {', to: 'JSON.stringify([template], (k, v) => {' },
  },
  'A6.options': {
    body: (c, M, t, h) => {
      const dir = h.tmpdir();
      const P = h.path.join(dir, 'p'), T = h.path.join(dir, 't.mustache'), D = h.path.join(dir, 'd.json');
      h.fs.mkdirSync(P);
      h.fs.writeFileSync(h.path.join(P, 'part.mustache'), 'P:{{n}}');
      h.fs.writeFileSync(h.path.join(dir, 'secret.mustache'), 'SECRET');
      h.fs.writeFileSync(D, '{"n":"x"}');
      const norm = (r) => ({ ...r, stdout: r.stdout.replace(/\n$/, '') });
      const run = (tpl, args, opts) => { h.fs.writeFileSync(T, tpl); return norm(h.node(c.work, ['bin/mustache-json', T, D, ...args], opts)); };
      t.eq('partials', run('{{>part}}|{{>none}}', ['--partials', P]).stdout, 'P:x|');
      t.eq('partial names are checked', run('[{{>../secret}}{{>.hid}}{{>a/b}}]', ['--partials', P]).stdout, '[]');
      t.eq('no --partials, no partials', run('[{{>part}}]', []).stdout, '[]');
      const out = h.path.join(dir, 'o.txt');
      let r = run('Hi {{n}}', ['--out', out]);
      t.eq('--out: nothing on stdout, status', [r.stdout, r.status], ['', 0]);
      t.eq('--out: file content', h.fs.readFileSync(out, 'utf8'), 'Hi x');
      r = run('Hi', ['--out', h.path.join(dir, 'no', 'such', 'o.txt')]);
      t.eq('--out: cannot write', [r.status, r.stdout, r.stderr], [73, '', 'mustache: cannot write "' + h.path.join(dir, 'no', 'such', 'o.txt') + '"\n']);
      const never = h.path.join(dir, 'never.txt');
      r = run('{{n}}', ['--mode', 'nope', '--out', never]);
      t.eq('a render error writes no file', [r.status, h.fs.existsSync(never)], [1, false]);
      t.eq('--tags', run('<%n%>{{n}}', ['--tags', '<% %>']).stdout, 'x{{n}}');
      for (const bad of ['<%', 'a b c', '<%  %>', '']) {
        r = run('x', ['--tags', bad]);
        t.eq('bad --tags ' + JSON.stringify(bad), [r.status, r.stderr], [64, 'mustache: invalid --tags value\n']);
      }
      t.eq('--var overrides', run('{{n}}', ['--var', 'n=z']).stdout, 'z');
      t.eq('--var keeps later = signs', run('{{{k}}}', ['--var', 'k=b=c']).stdout, 'b=c');
      t.eq('--var-json', run('{{#l}}{{.}}{{/l}}', ['--var-json', 'l=[1,2]']).stdout, '12');
      t.eq('the later one wins', run('{{n}}', ['--var', 'n=1', '--var-json', 'n=2']).stdout, '2');
      t.eq('options before the files', norm(h.node(c.work, ['bin/mustache-json', '--var', 'n=q', T, D])).stdout, 'q');
      for (const bad of ['x', '=x']) {
        r = run('x', ['--var', bad]);
        t.eq('bad --var ' + bad, [r.status, r.stderr], [64, 'mustache: invalid --var "' + bad + '"\n']);
      }
      r = run('x', ['--var-json', 'n={']);
      t.eq('bad --var-json', [r.status, r.stderr], [65, 'mustache: invalid JSON in --var-json "n"\n']);
      h.fs.writeFileSync(D, '[1]');
      r = run('x', ['--var', 'a=b']);
      t.eq('--var needs an object', [r.status, r.stderr], [65, 'mustache: --var needs a JSON object in "' + D + '"\n']);
      t.eq('an array is fine without --var', run('{{#.}}{{.}}{{/.}}', []).stdout, '1');
      h.fs.writeFileSync(D, '{"n":"x"}');
      r = norm(h.node(c.work, ['bin/mustache-json', '-', D], { input: 'in {{n}}' }));
      t.eq('template from standard input', r.stdout, 'in x');
      h.fs.writeFileSync(T, '{{n}}');
      r = h.node(c.work, ['bin/mustache-json', T, '-'], { input: '{"n":"y"}' });
      t.eq('data from standard input', r.stdout.replace(/\n$/, ''), 'y');
      r = h.node(c.work, ['bin/mustache-json', '-', '-'], { input: 'z' });
      t.eq('both from standard input', [r.status, r.stderr], [64, 'mustache: standard input can be used for one file only\n']);
    },
    mutant: { file: 'bin/mustache-json', from: "if (!/^[\\w.-]+$/.test(name) || name.startsWith('.')) return '';", to: '' },
  },
  'A6.cli': {
    body: (c, M, t, h) => {
      const dir = h.tmpdir();
      const T = h.path.join(dir, 't.mustache'), D = h.path.join(dir, 'd.json');
      h.fs.writeFileSync(D, '{}');
      const run = (tpl, args) => { h.fs.writeFileSync(T, tpl); const r = h.node(c.work, ['bin/mustache-json', ...args, T, D]); return { ...r, stdout: r.stdout.replace(/\n$/, '') }; };
      let r = h.node(c.work, ['bin/mustache-json', '--help']);
      t.eq('--help status', [r.status, r.stderr], [0, '']);
      t.ok('--help first line', r.stdout.startsWith('usage: mustache-json [options] <template-file> <data.json>\n'));
      r = h.node(c.work, ['bin/mustache-json', '--version']);
      t.eq('--version', [r.status, r.stdout], [0, 'mustache-json 4.2.0\n']);
      r = h.node(c.work, ['bin/mustache-json', '--nope', '/no/such/a', '/no/such/b']);
      t.eq('unknown option comes before any file is read', [r.status, r.stderr, r.stdout], [64, 'mustache: unknown option "--nope"\n', '']);
      r = h.node(c.work, ['bin/mustache-json', T, D, '--mode']);
      t.eq('missing value', [r.status, r.stderr], [64, 'mustache: option "--mode" needs a value\n']);
      r = h.node(c.work, ['bin/mustache-json', T]);
      t.eq('one file', r.status, 64);
      t.ok('one file: usage line', /^usage/.test(r.stderr));
      r = run('{{a}}', ['--strict']);
      t.eq('--strict', [r.status, r.stdout, r.stderr], [1, '', 'mustache: undefined variable "a"\n']);
      r = run('{{#a}}{{/a}}', ['--strict']);
      t.eq('--strict leaves sections alone', [r.status, r.stdout], [0, '']);
      r = run('{{#a}}{{/a}}', ['--strict-all']);
      t.eq('--strict-all sections', [r.status, r.stderr], [1, 'mustache: undefined section "a"\n']);
      r = run('{{>p}}', ['--strict-all']);
      t.eq('--strict-all partials', [r.status, r.stderr], [1, 'mustache: missing partial "p"\n']);
      r = run('x\n  {{a}}', ['--strict', '--json-errors']);
      t.eq('--json-errors', JSON.parse(r.stderr.trim()), { code: 'UNDEFINED_VARIABLE', message: 'mustache: undefined variable "a"', line: 2, column: 3 });
      t.eq('--json-errors is one line', r.stderr.trim().split('\n').length, 1);
      r = run('a', ['--mode', 'x', '--json-errors']);
      t.eq('--json-errors without a position', JSON.parse(r.stderr.trim()), { code: 'UNKNOWN_MODE', message: 'mustache: unknown mode "x"' });
      t.eq('comments are plain by default', run('a\n{{!-- c --}}\nb', []).stdout, 'a\n\nb');
      t.eq('--standalone-comments', run('a\n{{!-- c --}}\nb', ['--standalone-comments']).stdout, 'a\nb');
    },
    mutant: { file: 'bin/mustache-json', from: "console.log('mustache-json ' + Mustache.version)", to: "console.log('mustache ' + Mustache.version)" },
  },
};

export const WB = {  'B1.chain': {
    body: (c, M, t) => {
      const r = (tpl, v = {}, cfg) => M.render(tpl, v, undefined, cfg);
      t.is('first name wins', () => r('{{a ?? b ?? text}}', { a: 1, b: 2 }), '1');
      t.is('second name', () => r('{{a ?? b ?? text}}', { b: 2 }), '2');
      t.is('falsy names are skipped', () => r('{{a ?? b ?? c ?? text}}', { a: 0, b: '', c: false }), 'text');
      t.is('last is text, as written', () => r('{{a ?? b ?? two  words}}'), 'two  words');
      t.is('the text may look like a name', () => r('{{a ?? b}}', { b: 'B' }), 'b');
      t.is('empty text', () => r('[{{a ??}}]'), '[]');
      t.is('empty text after a name', () => r('[{{a ?? b ??}}]', { b: 3 }), '[3]');
      t.is('spaces around the parts are trimmed', () => r('[{{  a  ??  b  ??   t   }}]', { b: 1 }), '[1]');
      t.is('dotted names', () => r('{{u.name ?? u.nick ?? anon}}', { u: { nick: 'N' } }), 'N');
      t.is('an array: empty is falsy', () => r('{{l ?? none}}', { l: [] }), 'none');
      t.is('an array: not empty is its string form', () => r('{{l ?? none}}', { l: ['x', 'y'] }), 'x,y');
      t.is('NaN is falsy', () => r('{{n ?? none}}', { n: NaN }), 'none');
      t.is('a number', () => r('{{n ?? none}}', { n: 7 }), '7');
      t.is('a function value', () => r('{{f ?? none}}', { f: () => 'called' }), 'called');
      t.is('in a section', () => r('{{#l}}{{n ?? x}}{{/l}}', { l: [{ n: 1 }, {}, { n: 3 }] }), '1x3');
      t.is('parent context', () => r('{{#o}}{{top ?? x}}{{/o}}', { top: 't', o: {} }), 't');
      t.is('in a partial', () => M.render('{{>p}}', { n: 5 }, { p: '[{{n ?? x}}{{m ?? y}}]' }), '[5y]');
      t.is('with other delimiters', () => r('<%a ?? b ?? t%>', { b: 'B' }, { tags: ['<%', '%>'] }), 'B');
      t.is('a section is not special', () => r('{{#a ?? b}}x{{/a ?? b}}', { a: 1 }), '');
      t.is('a filter in a name', () => r('{{ a | trim ?? x }}', { a: '  ' }), 'x');
      t.is('a filter that keeps the value', () => r('{{ a | trim ?? x }}', { a: ' y ' }), 'y');
      t.thrown('an empty name', () => r('{{ ?? x}}'), (e) => e.code === 'INVALID_TAG' && e.message === 'mustache: invalid ?? tag "?? x"');
      t.thrown('an empty name in the middle', () => r('{{a ?? ?? x}}'), (e) => e.code === 'INVALID_TAG');
      t.is('not rendered, no error', () => r('{{#no}}{{ ?? x}}{{/no}}ok'), 'ok');
    },
    mutant: { file: 'lib/ext/default-tag.js', from: 'if (truthy(value)) {', to: 'if (value) {' },
  },
  'B1.forms': {
    body: (c, M, t) => {
      const r = (tpl, v = {}, cfg) => M.render(tpl, v, undefined, cfg);
      t.is('triple, value', () => r('{{{a ?? x}}}', { a: '<i>' }), '<i>');
      t.is('triple, text', () => r('{{{a ?? x y}}}'), 'x y');
      t.is('ampersand, value', () => r('{{& a ?? x}}', { a: '<i>' }), '<i>');
      t.is('ampersand, chain', () => r('{{&a ?? b ?? x}}', { b: '&' }), '&');
      t.is('the marker option', () => r('{{a ?: x}}', {}, { fallbackMarker: '?:' }), 'x');
      t.is('another marker, a value', () => r('{{a ?: b ?: x}}', { b: 'B' }, { fallbackMarker: '?:' }), 'B');
      t.is('the old marker is text then', () => r('{{a ?? x}}', { a: 1 }, { fallbackMarker: '?:' }), '');
      t.is('four characters', () => r('{{a !?!? x}}', {}, { fallbackMarker: '!?!?' }), 'x');
      for (const bad of ['?', '?????', 'ab', '', 5, null, '|?']) {
        t.thrown('invalid marker ' + JSON.stringify(bad), () => r('x', {}, { fallbackMarker: bad }), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: invalid fallbackMarker');
      }
      t.is('undefined marker is the default', () => r('{{a ?? x}}', {}, { fallbackMarker: undefined }), 'x');
      t.is('no config', () => r('{{a ?? x}}'), 'x');
      t.is('the array form of the config', () => M.render('<%a ?? x%>', {}, undefined, ['<%', '%>']), 'x');
      t.is('names without a marker are untouched', () => r('{{a}}{{{b}}}', { a: '<', b: '<' }), '&lt;<');
      t.eq('fallbacksOf', M.fallbacksOf('a {{x ?? y ?? z}}\n{{{p ?? q}}} {{#s}}{{n ??}}{{/s}} {{plain}}'), [
        { names: ['x', 'y'], text: 'z', line: 1, raw: false }, { names: ['p'], text: 'q', line: 2, raw: true }, { names: ['n'], text: '', line: 2, raw: false }]);
      t.eq('fallbacksOf with tags', M.fallbacksOf('<%a ?? b%>{{c ?? d}}', ['<%', '%>']), [{ names: ['a'], text: 'b', line: 1, raw: false }]);
      t.eq('fallbacksOf with a marker', M.fallbacksOf('{{a ?: b}}{{c ?? d}}', undefined, '?:'), [{ names: ['a'], text: 'b', line: 1, raw: false }]);
      t.eq('fallbacksOf: none', M.fallbacksOf('x{{a}}'), []);
      t.thrown('fallbacksOf: a template that does not parse', () => M.fallbacksOf('{{#a}}'), (e) => e.code === 'UNCLOSED_SECTION');
    },
    mutant: { file: 'lib/ext/default-tag.js', from: '/^[?!:~=]{2,4}$/', to: '/^[?!:~=]{2,5}$/' },
  },
  'B2.pad': {
    body: (c, M, t) => {
      const f = (tag, v) => M.render('{{{ v | ' + tag + ' }}}', { v });
      t.is('padstart with a character', () => f('padstart 5 0', 7), '00007');
      t.is('padstart with spaces', () => f('padstart 5', 'ab'), '   ab');
      t.is('padstart with a longer filler, cut', () => f('padstart 7 "xy"', 'ab'), 'xyxyxab');
      t.is('padstart, already long enough', () => f('padstart 2 0', 'abc'), 'abc');
      t.is('padstart, empty filler', () => f('padstart 5 ""', 'ab'), 'ab');
      t.is('padend', () => f('padend 4 "ab"', 'x'), 'xaba');
      t.is('padend with spaces', () => f('padend 4', 'x'), 'x   ');
      for (const bad of ['x', '-1', '1.5', '']) t.is('invalid width ' + JSON.stringify(bad), () => f('padstart ' + (bad === '' ? '""' : bad) + ' 0', 'ab'), 'ab');
      t.is('no width', () => f('padend', 'ab'), 'ab');
      t.is('center, even', () => f('center 6 "*"', 'ab'), '**ab**');
      t.is('center, odd: the extra one on the right', () => f('center 5 "*"', 'ab'), '*ab**');
      t.is('center with spaces', () => f('center 5', 'ab'), ' ab  ');
      t.is('center, no room', () => f('center 2 "*"', 'abc'), 'abc');
      t.is('repeat', () => f('repeat 3', 'ab'), 'ababab');
      t.is('repeat zero', () => f('repeat 0', 'ab'), '');
      t.is('repeat limit', () => f('repeat 100', 'a').length, 100);
      t.is('repeat over the limit', () => f('repeat 101', 'ab'), 'ab');
      t.is('repeat, not a number', () => f('repeat x', 'ab'), 'ab');
      t.is('indent', () => f('indent 2', 'a\n\nb'), '  a\n\n  b');
      t.is('indent zero', () => f('indent 0', 'a'), 'a');
      t.is('indent, bad width', () => f('indent -1', 'a'), 'a');
      t.is('number', () => f('padstart 3 0', 5), '005');
      t.is('missing', () => M.render('[{{{ v | padstart 3 }}}]', {}), '[]');
    },
    mutant: { file: 'lib/ext/filters-text-more.js', from: 'const left = Math.floor((width - s.length) / 2);', to: 'const left = Math.ceil((width - s.length) / 2);' },
  },
  'B2.edit': {
    body: (c, M, t) => {
      const f = (tag, v) => M.render('{{{ v | ' + tag + ' }}}', { v });
      t.is('replace all', () => f('replace a b', 'banana'), 'bbnbnb');
      t.is('replace with quoted words', () => f('replace "a b" _', 'xa by a b'), 'x_y _');
      t.is('replace is literal', () => f('replace . -', 'a.b.c'), 'a-b-c');
      t.is('replace without a new text deletes', () => f('replace a', 'banana'), 'bnn');
      t.is('replace with nothing to find', () => f('replace "" x', 'abc'), 'abc');
      t.is('reverse', () => f('reverse', 'abc'), 'cba');
      t.is('reverse keeps surrogate pairs', () => f('reverse', 'ab\ud83d\ude00'), '\ud83d\ude00ba');
      t.is('wrap', () => f('wrap 10', 'the quick brown fox'), 'the quick\nbrown fox');
      t.is('wrap fits exactly', () => f('wrap 9', 'the quick brown fox'), 'the quick\nbrown fox');
      t.is('wrap keeps a long word whole', () => f('wrap 3', 'a elephant b'), 'a\nelephant\nb');
      t.is('wrap keeps the lines of the text', () => f('wrap 20', 'one two\nthree'), 'one two\nthree');
      t.is('wrap squeezes the spaces', () => f('wrap 20', 'a   b'), 'a b');
      t.is('wrap, bad width', () => f('wrap 0', 'a  b'), 'a  b');
      t.is('truncatewords', () => f('truncatewords 2', 'a  b c d'), 'a b\u2026');
      t.is('truncatewords, short enough: untouched', () => f('truncatewords 3', 'a  b c'), 'a  b c');
      t.is('truncatewords, bad count', () => f('truncatewords 0', 'a  b c'), 'a  b c');
      t.is('striptags', () => f('striptags', 'a <b class="x">b</b> <br/>c'), 'a b c');
      t.is('striptags leaves a lone <', () => f('striptags', '1 < 2'), '1 < 2');
      t.is('default replaces an empty string', () => f('default "n/a"', ''), 'n/a');
      t.is('default keeps a value', () => f('default x', 'v'), 'v');
      t.is('default keeps zero', () => f('default x', 0), '0');
      t.is('default without text', () => M.render('[{{{ v | default }}}]', { v: '' }), '[]');
      t.is('default does not replace a missing value', () => M.render('[{{{ v | default x }}}]', {}), '[]');
      for (const name of ['truncate', 'slug', 'padstart', 'padend', 'center', 'repeat', 'indent', 'replace', 'reverse', 'wrap', 'truncatewords', 'striptags', 'default']) {
        t.ok('listed ' + name, M.registry.filterNames().includes(name));
      }
    },
    mutant: { file: 'lib/ext/filters-text-more.js', from: "String(v).split(from).join(to === undefined ? '' : to)", to: "String(v).replace(from, to === undefined ? '' : to)" },
  },
  'B3.options': {
    body: (c, M, t) => {
      const j = (v, jsonOptions, mode = 'json') => M.render('{{v}}', { v }, undefined, { mode, jsonOptions });
      t.is('plain by default', () => j('café </a> 😀'), 'café </a> 😀');
      t.is('ascii', () => j('café 😀', { ascii: true }), 'caf\\u00e9 \\ud83d\\ude00');
      t.is('ascii leaves ASCII', () => j('a"b', { ascii: true }), 'a\\"b');
      t.is('slash', () => j('a/b</a>', { slash: true }), 'a\\/b<\\/a>');
      t.is('html', () => j('<a&b>', { html: true }), '\\u003ca\\u0026b\\u003e');
      t.is('html also escapes the line separators', () => j('a b ', { html: true }), 'a\\u2028b\\u2029');
      t.is('controls', () => j('a\u007fb\u0085c', { controls: true }), 'a\\u007fb\\u0085c');
      t.is('without controls', () => j('a\u007fb'), 'a\u007fb');
      t.is('two options together', () => j('é/<', { ascii: true, slash: true }), '\\u00e9\\/<');
      t.is('all four', () => j('é/<\u007f', { ascii: true, slash: true, html: true, controls: true }), '\\u00e9\\/\\u003c\\u007f');
      t.is('false is off', () => j('é', { ascii: false }), 'é');
      t.is('round trip with ascii', () => JSON.parse('"' + j('café 😀  ', { ascii: true, html: true }) + '"'), 'café 😀  ');
      t.is('triple tags stay raw', () => M.render('{{{v}}}', { v: '"é' }, undefined, { mode: 'json', jsonOptions: { ascii: true } }), '"é');
      t.is('tags and the option', () => M.render('<%v%>', { v: 'é' }, undefined, { mode: 'json', tags: ['<%', '%>'], jsonOptions: { ascii: true } }), '\\u00e9');
      const bad = (jsonOptions, mode = 'json') => { try { M.render('x', {}, undefined, { mode, jsonOptions }); return 'no error'; } catch (e) { return [e.code, e.message]; } };
      t.eq('not an object', bad('x'), ['INVALID_OPTION', 'mustache: jsonOptions must be an object']);
      t.eq('null', bad(null), ['INVALID_OPTION', 'mustache: jsonOptions must be an object']);
      t.eq('unknown key', bad({ x: 1 }), ['INVALID_OPTION', 'mustache: unknown json option "x"']);
      t.eq('not a boolean', bad({ slash: 'yes' }), ['INVALID_OPTION', 'mustache: json option "slash" must be true or false']);
      t.eq('ignored in another mode', bad({ x: 1 }, 'html'), 'no error');
      t.is('ignored without a mode', () => M.render('x', {}, undefined, { jsonOptions: { x: 1 } }), 'x');
      t.is('maxLength cuts', () => j('abcdef', { maxLength: 3 }), 'abc…');
      t.is('maxLength, short enough', () => j('abc', { maxLength: 3 }), 'abc');
      t.is('maxLength counts characters, not code units', () => j('\ud83d\ude00\ud83d\ude00\ud83d\ude00', { maxLength: 2 }), '\ud83d\ude00\ud83d\ude00…');
      t.is('maxLength before the escapes', () => j('a"bcd', { maxLength: 2, ascii: true }), 'a\\"\\u2026');
      t.is('maxLength with raw tags is not used', () => M.render('{{{v}}}', { v: 'abcdef' }, undefined, { mode: 'json', jsonOptions: { maxLength: 3 } }), 'abcdef');
      for (const v of [0, -1, 1.5, '3', null]) t.eq('invalid maxLength ' + JSON.stringify(v), bad({ maxLength: v }), ['INVALID_OPTION', 'mustache: json option "maxLength" must be a whole number of at least 1']);
      t.eq('the booleans are checked before maxLength', bad({ maxLength: 0, ascii: 1 }), ['INVALID_OPTION', 'mustache: json option "ascii" must be true or false']);
    },
    mutant: { file: 'lib/ext/_json.js', from: "if (opts.slash) out = out.replace(/\\//g, '\\\\/');", to: '' },
  },
  'B3.helpers': {
    body: (c, M, t) => {
      t.is('escape', () => M.json.escape('a"b'), 'a\\"b');
      t.is('escape with options', () => M.json.escape('é', { ascii: true }), '\\u00e9');
      t.thrown('escape checks the options', () => M.json.escape('x', { ascii: 'no' }), (e) => e.code === 'INVALID_OPTION');
      t.is('unescape', () => M.json.unescape('a\\u0041\\n\\"'), 'aA\n"');
      t.thrown('unescape of bad text', () => M.json.unescape('a"b'), (e) => e.code === 'INVALID_JSON_STRING' && e.message === 'mustache: invalid JSON string text');
      t.thrown('unescape of a lone backslash', () => M.json.unescape('a\\'), (e) => e.code === 'INVALID_JSON_STRING');
      t.is('jsonescape', () => M.render('{{{ v | jsonescape }}}', { v: 'a"/' }), 'a\\"/');
      t.is('jsonescape with flags', () => M.render('{{{ v | jsonescape ascii }}}', { v: 'é/' }), '\\u00e9\/');
      t.is('jsonquote', () => M.render('{{{ v | jsonquote }}}', { v: 'a"b' }), '"a\\"b"');
      t.is('jsonquote with html', () => M.render('{{{ v | jsonquote html }}}', { v: '<' }), '"\\u003c"');
      t.is('unknown words are ignored', () => M.render('{{{ v | jsonquote nothing }}}', { v: 'a' }), '"a"');
      t.is('output is escaped like any filter output', () => M.render('{{ v | jsonquote }}', { v: 'a' }), '&quot;a&quot;');
      t.is('missing value', () => M.render('[{{{ v | jsonquote }}}]', {}), '[]');
      t.ok('listed', ['jsonescape', 'jsonquote'].every((n) => M.registry.filterNames().includes(n)));
    },
    mutant: { file: 'lib/ext/mode-json.js', from: "'\"' + escape(v, flags(list)) + '\"'", to: 'escape(v, flags(list))' },
  },
  'B4.object': {
    body: (c, M, t) => {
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
    },
    mutant: { file: 'lib/ext/max-depth.js', from: 'open[kind] > opts[kind]', to: 'open[kind] >= opts[kind]' },
  },
  'B4.count': {
    body: (c, M, t) => {
      t.eq('no tags', M.depthOf('x{{a}}'), 0);
      t.eq('a section', M.depthOf('{{#a}}{{/a}}'), 1);
      t.eq('an inverted section', M.depthOf('{{^a}}{{/a}}'), 1);
      t.eq('three levels', M.depthOf('{{#a}}{{^b}}{{#c}}{{/c}}{{/b}}{{/a}}'), 3);
      t.eq('the deepest of siblings', M.depthOf('{{#a}}{{/a}}{{#b}}{{#c}}{{/c}}{{/b}}{{#d}}{{/d}}'), 2);
      t.eq('a partial tag', M.depthOf('{{>p}}'), 1);
      t.eq('a partial in a section', M.depthOf('{{#a}}{{>p}}{{/a}}'), 2);
      t.eq('other tags are not levels', M.depthOf('{{#a}}{{x}}{{{y}}}{{! c }}{{/a}}'), 1);
      t.eq('with tags', M.depthOf('<%#a%><%#b%><%/b%><%/a%>', ['<%', '%>']), 2);
      t.thrown('a template that does not parse', () => M.depthOf('{{#a}}'), (e) => e.code === 'UNCLOSED_SECTION');
      const lambda = { f() { return (text, render) => render(text); }, a: true };
      t.is('a lambda section and the sections it renders', () => M.render('{{#f}}{{#a}}x{{/a}}{{/f}}', lambda, undefined, { maxDepth: { total: 2 } }), 'x');
      t.thrown('are counted together', () => M.render('{{#f}}{{#a}}x{{/a}}{{/f}}', lambda, undefined, { maxDepth: { total: 1 } }), (e) => e.code === 'DEPTH_EXCEEDED');
      const deep = '{{#a}}{{#a}}{{#a}}x{{/a}}{{/a}}{{/a}}';
      t.thrown('over the limit', () => M.render(deep, { a: true }, undefined, { maxDepth: { total: 2 } }), (e) => e.code === 'DEPTH_EXCEEDED');
      t.is('the count starts again after an error', () => M.render(deep, { a: true }, undefined, { maxDepth: { total: 3 } }), 'x');
      t.thrown('a recursive partial', () => M.render('{{>r}}', {}, { r: '{{>r}}' }, { maxDepth: { total: 4 } }), (e) => e.code === 'DEPTH_EXCEEDED' && e.depth === 5);
      t.is('and again after a recursive one', () => M.render('{{#a}}x{{/a}}', { a: true }, undefined, { maxDepth: { total: 1 } }), 'x');
    },
    mutant: { file: 'lib/ext/max-depth.js', from: "t[0] === '#' || t[0] === '^' ? 1 + deepest(t[4])", to: "t[0] === '#' || t[0] === '^' ? deepest(t[4])" },
  },
  'B5.stats': {
    body: (c, M, t) => {
      const reset = () => { M.setCacheLimit(Infinity); M.setCacheMaxChars(Infinity); M.setCachePolicy('lru'); M.clearCache(); M.cacheStats(true); };
      reset();
      t.eq('empty', M.cacheStats(), { hits: 0, misses: 0, evictions: 0, size: 0, chars: 0, limit: Infinity, maxChars: Infinity, policy: 'lru' });
      M.render('a{{x}}', {});
      M.render('a{{x}}', {});
      t.eq('a miss then a hit', M.cacheStats(), { hits: 1, misses: 1, evictions: 0, size: 1, chars: 12, limit: Infinity, maxChars: Infinity, policy: 'lru' });
      t.eq('the keys are the library\'s own', M.cacheKeys(), ['a{{x}}:{{:}}']);
      M.render('<%x%>', {}, undefined, ['<%', '%>']);
      t.eq('keys with other tags, oldest first', M.cacheKeys(), ['a{{x}}:{{:}}', '<%x%>:<%:%>']);
      const before = M.cacheStats();
      t.ok('has', M.cacheHas('a{{x}}') && M.cacheHas('<%x%>', ['<%', '%>']) && !M.cacheHas('a{{x}}', ['<%', '%>']) && !M.cacheHas('zzz'));
      t.eq('has is not a use', M.cacheStats(), before);
      t.eq('partials are cached too', (M.render('{{>p}}', {}, { p: 'zz' }), M.cacheKeys().slice(2)), ['{{>p}}:{{:}}', 'zz:{{:}}']);
      t.eq('stats(true) gives the counts and resets them', [M.cacheStats(true).misses, M.cacheStats().misses, M.cacheStats().size], [4, 0, 4]);
      t.ok('drop', M.cacheDrop('zz') === true && M.cacheDrop('zz') === false);
      t.eq('drop takes the key from the characters, no eviction', [M.cacheStats().chars === M.cacheKeys().reduce((n, k) => n + k.length, 0), M.cacheStats().evictions, M.cacheStats().size], [true, 0, 3]);
      M.setCacheLimit(1);
      t.eq('lowering the limit is counted as evictions', [M.cacheStats().evictions, M.cacheStats().size, M.cacheStats().limit], [2, 1, 1]);
      M.clearCache();
      t.eq('clear empties but keeps the counts', [M.cacheStats().size, M.cacheStats().chars, M.cacheStats().evictions], [0, 0, 2]);
      reset();
      t.eq('warm', M.cacheWarm(['p', 'q', 'p']), 2);
      t.eq('warm: all cached', M.cacheWarm(['p', 'q']), 0);
      t.eq('warm with tags', M.cacheWarm(['p'], ['<%', '%>']), 1);
      t.eq('warm cached them', [M.cacheHas('q'), M.cacheHas('p', ['<%', '%>'])], [true, true]);
      t.eq('warm counts like parses', [M.cacheStats().misses, M.cacheStats().hits], [3, 3]);
      for (const bad of ['p', null, [1], undefined, { length: 1 }]) {
        t.thrown('warm needs strings in an array: ' + JSON.stringify(bad), () => M.cacheWarm(bad), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: cacheWarm needs an array of templates');
      }
      t.thrown('warm parses for real', () => M.cacheWarm(['{{#a}}']), (e) => e.code === 'UNCLOSED_SECTION');
      reset();
    },
    mutant: { file: 'lib/ext/cache-limit.js', from: 'Mustache.cacheKeys = () => [...map.keys()];', to: 'Mustache.cacheKeys = () => [...map.keys()].reverse();' },
  },
  'B5.policy': {
    body: (c, M, t) => {
      const reset = () => { M.setCacheLimit(Infinity); M.setCacheMaxChars(Infinity); M.setCachePolicy('lru'); M.clearCache(); M.cacheStats(true); };
      reset();
      for (const bad of ['lfu', undefined, 5, null, 'LRU']) {
        t.thrown('invalid policy ' + String(bad), () => M.setCachePolicy(bad), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: cache policy must be "lru" or "fifo"');
      }
      t.eq('policy kept after a failed set', M.cacheStats().policy, 'lru');
      M.setCachePolicy('fifo');
      t.eq('fifo is reported', M.cacheStats().policy, 'fifo');
      M.setCacheLimit(2);
      M.render('a', {}); M.render('b', {}); M.render('a', {}); M.render('c', {});
      t.eq('fifo: reading does not refresh', [M.cacheHas('a'), M.cacheHas('b'), M.cacheHas('c')], [false, true, true]);
      reset();
      M.setCacheMaxChars(30);
      M.render('a', {}); M.render('bb', {}); M.render('cc', {});
      t.eq('three keys fit in 30 characters', [M.cacheStats().chars, M.cacheKeys().length], [7 + 8 + 8, 3]);
      M.render('dd', {});
      t.eq('a fourth key does not: the oldest goes', [M.cacheHas('a'), M.cacheHas('dd'), M.cacheStats().chars, M.cacheStats().evictions], [false, true, 24, 1]);
      M.setCacheMaxChars(16);
      t.eq('lowering the size drops at once', [M.cacheKeys().length, M.cacheStats().chars, M.cacheStats().evictions], [2, 16, 2]);
      reset();
      M.setCacheMaxChars(10);
      t.is('a key longer than the size still renders', () => M.render('a long template {{x}}', { x: 1 }), 'a long template 1');
      t.eq('and is not stored, and is no eviction', [M.cacheStats().size, M.cacheStats().evictions, M.cacheStats().chars], [0, 0, 0]);
      reset();
      M.setCacheLimit(2);
      M.setCacheMaxChars(16);
      M.render('a', {}); M.render('bb', {}); M.render('cc', {});
      t.eq('both bounds hold', [M.cacheHas('a'), M.cacheHas('bb'), M.cacheHas('cc')], [false, true, true]);
      for (const bad of [0, -1, 1.5, '5', NaN, null, undefined]) {
        t.thrown('invalid size ' + String(bad), () => M.setCacheMaxChars(bad), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: cache size must be a whole number of at least 1 or Infinity');
      }
      t.eq('size kept after a failed set', M.cacheStats().maxChars, 16);
      reset();
    },
    mutant: { file: 'lib/ext/cache-limit.js', from: 'if (key.length > maxChars) return;', to: '' },
  },
  'B6.options': {
    body: (c, M, t, h) => {
      const dir = h.tmpdir();
      const T = h.path.join(dir, 't.mustache');
      const put = (name, content) => { h.fs.mkdirSync(h.path.dirname(h.path.join(dir, name)), { recursive: true }); h.fs.writeFileSync(h.path.join(dir, name), content); return h.path.join(dir, name); };
      const r = (tpl, opts, view = { n: 'N' }) => { h.fs.writeFileSync(T, tpl); return M.renderFile(T, view, opts); };
      const err = (fn) => { try { fn(); return 'no error'; } catch (e) { return [e.code, e.message]; } };
      t.is('a byte order mark is dropped', () => r(Buffer.concat([Buffer.from([0xef, 0xbb, 0xbf]), Buffer.from('Hi {{n}}')])), 'Hi N');
      put('p.mustache', Buffer.concat([Buffer.from([0xef, 0xbb, 0xbf]), Buffer.from('P')]));
      t.is('also in a partial', () => r('{{>p}}', { partialsDir: dir }), 'P');
      h.fs.writeFileSync(T, Buffer.from([0x61, 0xe9, 0x62]));
      t.is('latin1', () => M.renderFile(T, {}, { encoding: 'latin1' }), 'aéb');
      t.is('utf8 by default', () => M.renderFile(T, {}), 'a�b');
      t.is('utf-8 is utf8', () => M.renderFile(T, {}, { encoding: 'utf-8' }), 'a�b');
      t.eq('an unsupported encoding', err(() => M.renderFile(T, {}, { encoding: 'utf16' })), ['INVALID_OPTION', 'mustache: unsupported encoding "utf16"']);
      t.is('line ends are kept by default', () => r('{{n}}\r\n{{>p}}', { partialsDir: dir }), 'N\r\nP');
      put('crlf.mustache', 'a\r\nb');
      t.is('eol: lf in the template', () => r('{{n}}\r\nx', { eol: 'lf' }), 'N\nx');
      t.is('eol: lf in a partial', () => r('{{>crlf}}', { partialsDir: dir, eol: 'lf' }), 'a\nb');
      t.is('eol: keep', () => r('{{>crlf}}', { partialsDir: dir, eol: 'keep' }), 'a\r\nb');
      put('p.html', 'H');
      t.is('partialsExt', () => r('{{>p}}', { partialsDir: dir, partialsExt: '.html' }), 'H');
      t.is('partials in memory win over the directory', () => r('{{>p}}', { partialsDir: dir, partials: { p: 'M' } }), 'M');
      t.is('partials in memory alone', () => r('{{>p}}{{>q}}', { partials: { p: 'M' } }), 'M');
      t.is('only own names of the partials object', () => r('[{{>constructor}}]', { partials: {} }), '[]');
      put('sub/q.mustache', 'Q');
      t.is('nested names', () => r('[{{>sub/q}}]', { partialsDir: dir, partialsNested: true }), '[Q]');
      put('big.mustache', '0123456789');
      t.is('a file of exactly maxBytes', () => r('{{>big}}', { partialsDir: dir, maxBytes: 10 }), '0123456789');
      t.eq('a partial over maxBytes', err(() => r('{{>big}}', { partialsDir: dir, maxBytes: 9 })), ['FILE_TOO_LARGE', 'mustache: file too large: "' + h.path.join(dir, 'big.mustache') + '"']);
      t.eq('a template over maxBytes', err(() => r('0123456789x', { maxBytes: 10 })), ['FILE_TOO_LARGE', 'mustache: file too large: "' + T + '"']);
      t.eq('a directory as the template', err(() => M.renderFile(dir, {})), ['NOT_A_FILE', 'mustache: not a file: "' + dir + '"']);
      h.fs.mkdirSync(h.path.join(dir, 'isdir.mustache'));
      t.eq('a directory as a partial', err(() => r('{{>isdir}}', { partialsDir: dir })), ['NOT_A_FILE', 'mustache: not a file: "' + h.path.join(dir, 'isdir.mustache') + '"']);
      for (const bad of ['x', null, [1]]) t.eq('options not an object ' + JSON.stringify(bad), err(() => M.renderFile(T, {}, bad)), ['INVALID_OPTION', 'mustache: renderFile options must be an object']);
      t.eq('unknown key', err(() => M.renderFile(T, {}, { dir: 1 })), ['INVALID_OPTION', 'mustache: unknown renderFile option "dir"']);
      for (const bad of ['html', '', '.', '.a.b']) t.eq('bad partialsExt ' + JSON.stringify(bad), err(() => M.renderFile(T, {}, { partialsExt: bad })), ['INVALID_OPTION', 'mustache: invalid partialsExt']);
      t.eq('bad eol', err(() => M.renderFile(T, {}, { eol: 'crlf' })), ['INVALID_OPTION', 'mustache: eol must be "keep" or "lf"']);
      for (const bad of [0, 1.5, '10', null]) t.eq('bad maxBytes ' + JSON.stringify(bad), err(() => M.renderFile(T, {}, { maxBytes: bad })), ['INVALID_OPTION', 'mustache: maxBytes must be a whole number of at least 1']);
      t.eq('unknown keys come first, then the encoding', err(() => M.renderFile(T, {}, { encoding: 'x', zzz: 1 })), ['INVALID_OPTION', 'mustache: unknown renderFile option "zzz"']);
      t.eq('the encoding before the extension', err(() => M.renderFile(T, {}, { encoding: 'x', partialsExt: 'y' })), ['INVALID_OPTION', 'mustache: unsupported encoding "x"']);
    },
    mutant: { file: 'lib/ext/_files.js', from: "if (opts.encoding === 'utf8' && text.charCodeAt(0) === 0xfeff) text = text.slice(1);", to: '' },
  },
  'B6.cache': {
    body: async (c, M, t, h) => {
      const dir = h.tmpdir();
      const T = h.path.join(dir, 't.mustache');
      const P = h.path.join(dir, 'p.mustache');
      h.fs.writeFileSync(T, 'one {{>p}}');
      h.fs.writeFileSync(P, 'P');
      const R = M.renderFile;
      const opts = { cache: true, partialsDir: dir };
      R.clear();
      t.eq('empty', R.stats(), { reads: 0, hits: 0, size: 0 });
      t.is('render', () => R(T, {}, opts), 'one P');
      t.eq('the template and the partial were read', R.stats(), { reads: 2, hits: 0, size: 2 });
      t.is('again', () => R(T, {}, opts), 'one P');
      t.eq('both came from the cache', R.stats(), { reads: 2, hits: 2, size: 2 });
      const before = h.fs.statSync(T);
      h.fs.writeFileSync(T, 'changed {{>p}}');
      h.fs.utimesSync(T, before.atimeMs / 1000, before.mtimeMs / 1000);
      t.is('a changed file is read again', () => R(T, {}, opts), 'changed P');
      t.eq('counted', R.stats(), { reads: 3, hits: 3, size: 2 });
      t.is('another line end setting is another entry', () => R(T, {}, { ...opts, eol: 'lf' }), 'changed P');
      t.eq('read again', [R.stats().reads, R.stats().hits], [5, 3]);
      R.clear();
      t.is('without the option nothing is cached', () => R(T, {}, { partialsDir: dir }), 'changed P');
      t.is('and again', () => R(T, {}, { partialsDir: dir }), 'changed P');
      t.eq('two renders, four reads, no cache', R.stats(), { reads: 4, hits: 0, size: 0 });
      R.clear();
      R(T, {}, opts);
      h.fs.rmSync(T);
      t.thrown('a removed file, though cached', () => R(T, {}, opts), (e) => e.code === 'FILE_NOT_FOUND' && e.message === 'mustache: file not found: "' + T + '"');
      R.clear();
      t.eq('clear resets', R.stats(), { reads: 0, hits: 0, size: 0 });
      h.fs.writeFileSync(T, 'async {{n}}');
      const promise = M.renderFileAsync(T, { n: 1 }, { partialsDir: dir });
      t.ok('a promise', promise instanceof Promise);
      t.eq('async result', await promise, 'async 1');
      const rej = async (fn) => { try { await fn(); return 'resolved'; } catch (e) { return [e.code, e.message]; } };
      t.eq('async, missing file', await rej(() => M.renderFileAsync(h.path.join(dir, 'none.mustache'), {})), ['FILE_NOT_FOUND', 'mustache: file not found: "' + h.path.join(dir, 'none.mustache') + '"']);
      t.eq('async, bad options rejects', await rej(() => M.renderFileAsync(T, {}, { eol: 'x' })), ['INVALID_OPTION', 'mustache: eol must be "keep" or "lf"']);
      t.eq('async, a render error rejects', await rej(() => M.renderFileAsync(T, {}, { config: { mode: 'nope' } })), ['UNKNOWN_MODE', 'mustache: unknown mode "nope"']);
    },
    mutant: { file: 'lib/ext/_files.js', from: ' && hit.key === opts.encoding + opts.eol)', to: ')' },
  },
};

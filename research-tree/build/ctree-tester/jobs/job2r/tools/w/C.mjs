export const WC = {  'C1.args': {
    body: (c, M, t) => {
      const r = (tpl, v = {}, cfg) => M.render(tpl, v, undefined, cfg);
      const err = (tpl, v, cfg) => { try { r(tpl, v, cfg); return 'no error'; } catch (e) { return [e.code, e.message]; } };
      t.is('a count from a name', () => r('{{#repeat n}}x{{/repeat}}', { n: 3 }), 'xxx');
      t.is('a dotted name', () => r('{{#repeat a.n}}x{{/repeat}}', { a: { n: 2 } }), 'xx');
      t.is('a name found in a parent context', () => r('{{#o}}{{#repeat n}}x{{/repeat}}{{/o}}', { n: 2, o: {} }), 'xx');
      t.is('spaces in the tag', () => r('{{#  repeat   2   }}x{{/ repeat }}'), 'xx');
      t.is('index and number', () => r('{{#repeat 3}}{{@index}}{{@number}} {{/repeat}}'), '01 12 23 ');
      t.is('count', () => r('{{#repeat 2}}{{@count}}{{/repeat}}'), '22');
      t.is('first and last as sections', () => r('{{#repeat 3}}{{#@first}}F{{/@first}}{{#@last}}L{{/@last}}.{{/repeat}}'), 'F..L.');
      t.is('first and last, one time', () => r('{{#repeat 1}}{{#@first}}F{{/@first}}{{#@last}}L{{/@last}}{{/repeat}}'), 'FL');
      t.is('inverted loop variables', () => r('{{#repeat 2}}{{^@last}}a{{/@last}}{{#@last}}b{{/@last}}{{/repeat}}'), 'ab');
      t.is('outer values stay visible', () => r('{{#repeat 2}}{{x}}{{@index}}{{/repeat}}', { x: 'v' }), 'v0v1');
      t.is('inside a list', () => r('{{#l}}{{#repeat 2}}{{.}}{{/repeat}}{{/l}}', { l: ['a', 'b'] }), 'aabb');
      t.is('a separator', () => r('{{#repeat 3 sep=", "}}{{@number}}{{/repeat}}'), '1, 2, 3');
      t.is('an empty separator', () => r('{{#repeat 2 sep=""}}x{{/repeat}}'), 'xx');
      t.is('a separator with a count from a name', () => r('{{#repeat n sep="-"}}x{{/repeat}}', { n: 2 }), 'x-x');
      t.is('no separator for one', () => r('{{#repeat 1 sep=", "}}x{{/repeat}}'), 'x');
      t.is('a repeat of the loop variables is escaped like any value', () => r('{{#repeat 1}}{{@first}}{{/repeat}}'), 'true');
      t.eq('a negative count', err('{{#repeat n}}x{{/repeat}}', { n: -1 }), ['INVALID_REPEAT', 'mustache: invalid repeat count "n"']);
      t.eq('a count that is not a number', err('{{#repeat n}}x{{/repeat}}', { n: '2' }), ['INVALID_REPEAT', 'mustache: invalid repeat count "n"']);
      t.eq('a missing count', err('{{#repeat n}}x{{/repeat}}', {}), ['INVALID_REPEAT', 'mustache: invalid repeat count "n"']);
      t.eq('a fraction', err('{{#repeat n}}x{{/repeat}}', { n: 1.5 }), ['INVALID_REPEAT', 'mustache: invalid repeat count "n"']);
      t.eq('a tag that does not fit', err('{{#repeat 2 by=3}}x{{/repeat}}'), ['INVALID_REPEAT', 'mustache: invalid repeat tag "2 by=3"']);
      t.is('a plain section called repeat is not special', () => r('{{#repeat}}x{{/repeat}}', { repeat: true }), 'x');
      t.is('remaining', () => r('{{#repeat 3}}{{@remaining}}{{/repeat}}'), '210');
      t.is('odd and even', () => r('{{#repeat 4}}{{#@odd}}o{{/@odd}}{{#@even}}e{{/@even}}{{/repeat}}'), 'oeoe');
      t.is('middle', () => r('{{#repeat 4}}{{#@middle}}m{{/@middle}}{{^@middle}}-{{/@middle}}{{/repeat}}'), '-mm-');
      t.is('one round has them all', () => r('{{#repeat 1}}{{@first}} {{@last}} {{@middle}} {{@odd}} {{@even}} {{@remaining}}{{/repeat}}'), 'true true false true false 0');
    },
    mutant: { file: 'lib/ext/repeat-tag.js', from: "parts.join(m[2] || '')", to: "parts.join('')" },
  },
  'C1.where': {
    body: (c, M, t) => {
      const r = (tpl, v = {}, cfg, partials) => M.render(tpl, v, partials, cfg);
      const err = (tpl, v, cfg) => { try { r(tpl, v, cfg); return 'no error'; } catch (e) { return [e.code, e.message]; } };
      t.is('in a partial', () => r('{{>p}}', {}, undefined, { p: '{{#repeat 2}}p{{@index}}{{/repeat}}' }), 'p0p1');
      t.is('in a partial from a function', () => r('{{>p}}', {}, undefined, () => '{{#repeat 2}}q{{/repeat}}'), 'qq');
      t.is('a partial inside the body', () => r('{{#repeat 2}}{{>p}}{{/repeat}}', {}, undefined, { p: '[{{@number}}]' }), '[1][2]');
      t.is('other delimiters', () => r('<%#repeat 2%>x<%/repeat%>', {}, { tags: ['<%', '%>'] }), 'xx');
      t.is('the ordinary tags are text with other delimiters', () => r('{{#repeat 2}}x{{/repeat}}', {}, { tags: ['<%', '%>'] }), '{{#repeat 2}}x{{/repeat}}');
      t.is('the array form of the config', () => r('<%#repeat 2%>x<%/repeat%>', {}, ['<%', '%>']), 'xx');
      t.eq('a nested repeat', err('{{#repeat 1}}{{#repeat 1}}x{{/repeat}}{{/repeat}}'), ['NESTED_REPEAT', 'mustache: repeat sections cannot nest']);
      t.eq('a nested repeat in a partial', err('{{>p}}', {}, undefined), 'no error');
      t.thrown('nested in a partial', () => r('{{>p}}', {}, undefined, { p: '{{#repeat 1}}{{#repeat 1}}x{{/repeat}}{{/repeat}}' }), (e) => e.code === 'NESTED_REPEAT');
      t.eq('the default limit', err('{{#repeat 1000}}{{/repeat}}'), 'no error');
      t.eq('over the default limit', err('{{#repeat 1001}}x{{/repeat}}'), ['REPEAT_LIMIT', 'mustache: repeat count 1001 is over the limit 1000']);
      t.eq('over the limit by a name', err('{{#repeat n}}x{{/repeat}}', { n: 5000 }), ['REPEAT_LIMIT', 'mustache: repeat count 5000 is over the limit 1000']);
      t.eq('maxRepeat', err('{{#repeat 4}}x{{/repeat}}', {}, { maxRepeat: 3 }), ['REPEAT_LIMIT', 'mustache: repeat count 4 is over the limit 3']);
      t.eq('maxRepeat can be raised', err('{{#repeat 1500}}{{/repeat}}', {}, { maxRepeat: 2000 }), 'no error');
      t.is('exactly maxRepeat', () => r('{{#repeat 3}}x{{/repeat}}', {}, { maxRepeat: 3 }), 'xxx');
      for (const bad of [0, -1, 1.5, '3', null, Infinity]) {
        t.eq('invalid maxRepeat ' + String(bad), err('x', {}, { maxRepeat: bad }), ['INVALID_OPTION', 'mustache: maxRepeat must be a whole number of at least 1']);
      }
      t.is('undefined maxRepeat is the default', () => r('{{#repeat 2}}x{{/repeat}}', {}, { maxRepeat: undefined }), 'xx');
      t.thrown('an unclosed repeat is a parse error', () => r('{{#repeat 2}}x'), (e) => e.code === 'UNCLOSED_SECTION');
      t.is('a lone closing tag stays as the parser sees it', () => { try { r('x{{/repeat}}'); return 'no error'; } catch (e) { return e.code; } }, 'UNOPENED_SECTION');
      t.is('Mustache.parse understands the tag', () => M.parse('{{#repeat 2}}x{{/repeat}}', ['{{', '}}']).length, 1);
    },
    mutant: { file: 'lib/ext/repeat-tag.js', from: 'if (n > max) throw', to: 'if (n > max + 1000000) throw' },
  },
  'C2.lists': {
    body: (c, M, t) => {
      const f = (tag, v) => M.render('{{{ v | ' + tag + ' }}}', { v });
      t.is('first of a list', () => f('first', [3, 1]), '3');
      t.is('first of a string', () => f('first', 'abc'), 'a');
      t.is('first N of a list', () => f('first 2 | join ,', [1, 2, 3]), '1,2');
      t.is('first N of a string', () => f('first 2', 'abc'), 'ab');
      t.is('first of an empty list', () => M.render('[{{{ v | first }}}]', { v: [] }), '[]');
      t.is('first of a number', () => f('first', 42), '42');
      t.is('last of a list', () => f('last', [3, 1]), '1');
      t.is('last of a string', () => f('last', 'abc'), 'c');
      t.is('last N', () => f('last 2 | join ,', [1, 2, 3]), '2,3');
      t.is('last N of a string', () => f('last 2', 'abc'), 'bc');
      t.is('last 0', () => f('last 0 | length', [1, 2]), '0');
      t.is('length of a list', () => f('length', [1, 2, 3]), '3');
      t.is('length of a string', () => f('length', 'abcd'), '4');
      t.is('length of an object', () => f('length', { a: 1, b: 2 }), '2');
      t.is('length of a number', () => f('length', 12345), '5');
      t.is('sort numbers', () => f('sort | join ,', [10, 9, 100]), '9,10,100');
      t.is('sort strings', () => f('sort | join ,', ['b', 'C', 'a']), 'C,a,b');
      t.is('sort mixed: as strings', () => f('sort | join ,', [10, 9, 'x']), '10,9,x');
      t.is('sort desc', () => f('sort desc | join ,', [1, 3, 2]), '3,2,1');
      t.is('sort by a key', () => f('sort by n | pick n | join ,', [{ n: 3 }, { n: 1 }, { n: 2 }]), '1,2,3');
      t.is('sort by a key, items without it last', () => f('sort by n | pick id | join ,', [{ id: 'x' }, { n: 2, id: 'b' }, { n: 1, id: 'a' }]), 'a,b,x');
      t.is('sort by a key, desc', () => f('sort desc by n | pick n | join ,', [{ n: 1 }, { n: 3 }, { n: 2 }]), '3,2,1');
      t.is('sort keeps the original', () => { const a = [2, 1]; f('sort', a); return a; }, [2, 1]);
      t.is('sort of a string', () => f('sort', 'ba'), 'ba');
      t.is('uniq', () => f('uniq | join ,', [1, 2, 1, 3, 2]), '1,2,3');
      t.is('uniq is strict', () => f('uniq | length', [1, '1', 1]), '2');
      t.is('flip', () => f('flip | join ,', [1, 2, 3]), '3,2,1');
      t.is('flip keeps the original', () => { const a = [1, 2]; f('flip', a); return a; }, [1, 2]);
      t.is('flip of a string', () => f('flip', 'ab'), 'ab');
      t.is('a filtered list feeds a section', () => M.render('{{#l | sort desc}}{{.}}{{/l | sort desc}}', { l: [1, 3, 2] }), '321');
    },
    mutant: { file: 'lib/ext/filters-data-more.js', from: "if (args.includes('desc')) present.reverse();", to: '' },
  },
  'C2.objects': {
    body: (c, M, t) => {
      const f = (tag, v) => M.render('{{{ v | ' + tag + ' }}}', { v });
      t.is('json with a width', () => f('json 2', { a: 1 }), '{\n  "a": 1\n}');
      t.is('json with width 10', () => f('json 10', [1]), '[\n          1\n]');
      t.is('keys', () => f('keys | join ,', { b: 1, a: 2 }), 'b,a');
      t.is('keys of a list', () => f('keys | join ,', ['x']), 'x');
      t.is('values', () => f('values | join ,', { a: 1, b: 2 }), '1,2');
      t.is('values of a string', () => f('values', 'x'), 'x');
      t.is('pick from a list of objects', () => f('pick n | join ,', [{ n: 1 }, { m: 2 }, { n: 3 }, 5, null]), '1,3');
      t.is('pick from an object', () => f('pick a', { a: 'A' }), 'A');
      t.is('pick a missing key', () => M.render('[{{{ v | pick z }}}]', { v: { a: 1 } }), '[]');
      t.is('pick only own keys', () => M.render('[{{{ v | pick toString }}}]', { v: { a: 1 } }), '[]');
      t.is('get', () => f('get a.b', { a: { b: 'x' } }), 'x');
      t.is('get through a list', () => f('get a.1.b', { a: [{ b: 1 }, { b: 2 }] }), '2');
      t.is('get a missing path', () => M.render('[{{{ v | get a.z.y }}}]', { v: { a: {} } }), '[]');
      t.is('get only own keys', () => M.render('[{{{ v | get toString }}}]', { v: { a: 1 } }), '[]');
      t.is('get without a path', () => f('get', { a: 1 }).length > 0, true);
      t.is('sum', () => f('sum', [1, 2, 3.5]), '6.5');
      t.is('sum of numeric strings, others ignored', () => f('sum', [1, '2', 'x', null, true, '']), '3');
      t.is('sum of nothing', () => f('sum', []), '0');
      t.is('min', () => f('min', [3, '1', 2]), '1');
      t.is('max', () => f('max', [3, '10', 2]), '10');
      t.is('min of nothing', () => M.render('[{{{ v | min }}}]', { v: [] }), '[]');
      t.is('max of words', () => M.render('[{{{ v | max }}}]', { v: ['a', 'b'] }), '[]');
      t.is('sum of a number', () => f('sum', 7), '7');
      t.is('chain', () => f('pick n | sum', [{ n: 1 }, { n: 2 }]), '3');
      for (const name of ['join', 'json', 'first', 'last', 'length', 'sort', 'uniq', 'flip', 'keys', 'values', 'pick', 'sum', 'min', 'max', 'get']) {
        t.ok('listed ' + name, M.registry.filterNames().includes(name));
      }
    },
    mutant: { file: 'lib/ext/filters-data-more.js', from: "if (cur === null || typeof cur !== 'object' || !Object.prototype.hasOwnProperty.call(cur, part)) return undefined;", to: "if (cur === null || typeof cur !== 'object') return undefined;" },
  },
  'C3.styles': {
    body: (c, M, t, h) => {
      const q = (v, shellOptions) => M.render('{{v}}', { v }, undefined, { mode: 'shell', shellOptions });
      t.is('double quotes', () => q('a b', { style: 'double' }), '"a b"');
      t.is('double: the special characters', () => q('a"b$c`d\\e', { style: 'double' }), '"a\\"b\\$c\\`d\\\\e"');
      t.is('double: the empty string', () => q('', { style: 'double' }), '""');
      t.is('double: a single quote needs nothing', () => q("it's", { style: 'double' }), '"it\'s"');
      t.is('ansi', () => q('a b', { style: 'ansi' }), "$'a b'");
      t.is('ansi: named escapes', () => q("a\\b'c\nd\re\tf", { style: 'ansi' }), "$'a\\\\b\\'c\\nd\\re\\tf'");
      t.is('ansi: other control characters', () => q('\u0001\u001f\u007f', { style: 'ansi' }), "$'\\x01\\x1f\\x7f'");
      t.is('ansi: the empty string', () => q('', { style: 'ansi' }), "$''");
      t.is('ansi: other characters stay', () => q('café "$', { style: 'ansi' }), "$'café \"$'");
      t.is('single is the default style', () => q('a b', { style: 'single' }), "'a b'");
      t.is('safe words stay bare', () => q('a_B-9/x.y:z,@%+=', { safe: true }), 'a_B-9/x.y:z,@%+=');
      t.is('a word with a space is quoted', () => q('a b', { safe: true }), "'a b'");
      t.is('the empty string is quoted', () => q('', { safe: true }), "''");
      t.is('a word with a dollar is quoted', () => q('a$b', { safe: true }), "'a$b'");
      t.is('safe with double', () => q('a b', { safe: true, style: 'double' }), '"a b"');
      t.is('safe with ansi, bare', () => q('abc', { safe: true, style: 'ansi' }), 'abc');
      t.is('safe false is quoting all', () => q('abc', { safe: false }), "'abc'");
      t.is('numbers', () => q(12, { safe: true }), '12');
      t.is('triple tags stay raw', () => M.render('{{{v}}}', { v: "it's" }, undefined, { mode: 'shell', shellOptions: { style: 'double' } }), "it's");
      t.is('with other delimiters', () => M.render('<%v%>', { v: 'a b' }, undefined, { mode: 'shell', tags: ['<%', '%>'], shellOptions: { style: 'double' } }), '"a b"');
      const values = ['plain', 'a b', '$(touch /tmp/pwned2)', '`id`', "it's", 'a;b', '*', 'new\nline', '-n', '\\', '"dq"', '~', '$HOME', 'tab\there', 'x\\ny', '!history', 'café'];
      for (const style of ['double', 'ansi']) {
        for (const v of values) {
          const cmd = M.render('printf %s {{v}}', { v }, undefined, { mode: 'shell', shellOptions: { style } });
          const r = h.spawn('bash', [], { input: cmd + '\n' });
          t.eq(style + ' word ' + JSON.stringify(v), r.stdout, v);
        }
      }
      t.ok('nothing executed', !h.fs.existsSync('/tmp/pwned2'));
    },
    mutant: { file: 'lib/ext/_shell.js', from: "if (opts.style === 'double') return '\"' + s.replace(/[\\\\\"$`]/g, '\\\\$&') + '\"';", to: "if (opts.style === 'double') return '\"' + s.replace(/[\\\\\"`]/g, '\\\\$&') + '\"';" },
  },
  'C3.api': {
    body: (c, M, t, h) => {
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
    },
    mutant: { file: 'lib/ext/mode-shell.js', from: "Array.isArray(v) ? v.map((x) => quote(x, flags(list))).join(' ')", to: "Array.isArray(v) ? v.map((x) => quote(x, flags(list))).join(',')" },
  },
  'C4.entries': {
    body: (c, M, t) => {
      const at = (required, view = {}) => { try { M.render('x', view, undefined, { required }); return 'ok'; } catch (e) { return [e.code, e.message]; } };
      const wrong = (type, value) => at([{ name: 'v', type }], { v: value });
      t.eq('number given a string', wrong('number', '5'), ['WRONG_TYPE', 'mustache: required variable "v" must be a number']);
      t.eq('string given a number', wrong('string', 5), ['WRONG_TYPE', 'mustache: required variable "v" must be a string']);
      t.eq('boolean given a word', wrong('boolean', 'x'), ['WRONG_TYPE', 'mustache: required variable "v" must be a boolean']);
      t.eq('array given an object', wrong('array', {}), ['WRONG_TYPE', 'mustache: required variable "v" must be an array']);
      t.eq('object given an array', wrong('object', []), ['WRONG_TYPE', 'mustache: required variable "v" must be an object']);
      for (const [type, value] of [['number', 0], ['string', ''], ['boolean', false], ['array', []], ['object', {}]]) t.eq('right ' + type, wrong(type, value), 'ok');
      t.eq('a name without a type', at([{ name: 'a' }], {})[0], 'MISSING_VARIABLE');
      t.eq('a name that is there', at([{ name: 'a' }], { a: 0 }), 'ok');
      t.eq('the dotted name of an entry', at([{ name: 'u.n', type: 'number' }], { u: { n: 1 } }), 'ok');
      t.eq('optional and missing', at([{ name: 'a', type: 'number', optional: true }], {}), 'ok');
      t.eq('optional and present, wrong', at([{ name: 'a', type: 'number', optional: true }], { a: 'x' })[0], 'WRONG_TYPE');
      t.eq('optional false', at([{ name: 'a', optional: false }], {})[0], 'MISSING_VARIABLE');
      t.eq('one of, none there', at([{ oneOf: ['a', 'b'] }], {}), ['MISSING_ONE_OF', 'mustache: one of "a", "b" is required']);
      t.eq('one of, the second there', at([{ oneOf: ['a', 'b'] }], { b: 1 }), 'ok');
      t.eq('one of, falsy values are there', at([{ oneOf: ['a', 'b', 'c'] }], { c: false }), 'ok');
      t.eq('one of, three names', at([{ oneOf: ['a', 'b', 'c'] }], {})[1], 'mustache: one of "a", "b", "c" is required');
      t.eq('entries in order', at(['a', { name: 'b', type: 'number' }, { oneOf: ['x', 'y'] }], { a: 1, b: 'q' }), ['WRONG_TYPE', 'mustache: required variable "b" must be a number']);
      t.eq('a plain name first', at(['a', { name: 'b', type: 'number' }], { b: 'q' })[0], 'MISSING_VARIABLE');
      const bad = (required) => at(required);
      t.eq('an entry that is not a name or an object', bad([5]), ['INVALID_OPTION', 'mustache: required must be an array of names']);
      t.eq('an array entry', bad([['a']]), ['INVALID_OPTION', 'mustache: required must be an array of names']);
      t.eq('a null entry', bad([null]), ['INVALID_OPTION', 'mustache: required must be an array of names']);
      t.eq('unknown key', bad([{ name: 'a', must: 1 }]), ['INVALID_OPTION', 'mustache: unknown required entry key "must"']);
      t.eq('no name', bad([{ type: 'number' }]), ['INVALID_OPTION', 'mustache: required entry needs a name']);
      t.eq('empty name', bad([{ name: '' }]), ['INVALID_OPTION', 'mustache: required entry needs a name']);
      t.eq('unknown type', bad([{ name: 'x', type: 'date' }]), ['INVALID_OPTION', 'mustache: invalid type "date" for required variable "x"']);
      t.eq('an inherited name is no type', bad([{ name: 'x', type: 'toString' }]), ['INVALID_OPTION', 'mustache: invalid type "toString" for required variable "x"']);
      t.eq('optional not a boolean', bad([{ name: 'x', optional: 'yes' }]), ['INVALID_OPTION', 'mustache: required entry "optional" must be true or false']);
      t.eq('one of with one name', bad([{ oneOf: ['a'] }]), ['INVALID_OPTION', 'mustache: oneOf needs at least two names']);
      t.eq('one of with numbers', bad([{ oneOf: ['a', 1] }]), ['INVALID_OPTION', 'mustache: oneOf needs at least two names']);
      t.eq('one of with a type', bad([{ oneOf: ['a', 'b'], type: 'number' }]), ['INVALID_OPTION', 'mustache: oneOf cannot be combined with other keys']);
      t.eq('the entries are checked before the values', at([{ name: 'a', type: 'date' }, 'b'], { a: 1, b: 1 })[0], 'INVALID_OPTION');
    },
    mutant: { file: 'lib/ext/_required.js', from: "(e.type === 'array' || e.type === 'object' ? 'an ' : 'a ')", to: "'a '" },
  },
  'C4.all': {
    body: (c, M, t) => {
      const run = (config, view = {}, template = 'x') => { try { M.render(template, view, undefined, config); return 'ok'; } catch (e) { return [e.code, e.problems]; } };
      const required = ['a', { name: 'n', type: 'number' }, { oneOf: ['x', 'y'] }, 'b'];
      t.eq('all the problems, in order', run({ required, requiredAll: true }, { n: '5' }), ['MISSING_VARIABLE', [
        { code: 'MISSING_VARIABLE', name: 'a' }, { code: 'WRONG_TYPE', name: 'n' }, { code: 'MISSING_ONE_OF', name: 'x,y' }, { code: 'MISSING_VARIABLE', name: 'b' }]]);
      t.eq('the error is the first problem, others are not listed without the flag', run({ required }, { n: '5' }), ['MISSING_VARIABLE', undefined]);
      t.eq('requiredAll false', run({ required, requiredAll: false }, {}), ['MISSING_VARIABLE', undefined]);
      t.eq('a render with nothing wrong', run({ required: ['a'], requiredAll: true }, { a: 1 }), 'ok');
      t.eq('the first problem decides the code', run({ required: [{ name: 'n', type: 'number' }, 'a'], requiredAll: true }, { n: 'x' })[0], 'WRONG_TYPE');
      const tpl = '{{a}} {{{b}}} {{c | trim}} {{& d}} {{#s}}{{inner}}{{/s}} {{.}}';
      t.eq('requiredFromTemplate', run({ requiredFromTemplate: true, requiredAll: true }, { a: 1 }, tpl), ['MISSING_VARIABLE', [
        { code: 'MISSING_VARIABLE', name: 'b' }, { code: 'MISSING_VARIABLE', name: 'c' }, { code: 'MISSING_VARIABLE', name: 'd' }]]);
      t.eq('explicit entries come first', run({ required: ['z'], requiredFromTemplate: true, requiredAll: true }, { a: 1, b: 1, c: 1 }, tpl), ['MISSING_VARIABLE', [
        { code: 'MISSING_VARIABLE', name: 'z' }, { code: 'MISSING_VARIABLE', name: 'd' }]]);
      t.eq('everything there', run({ requiredFromTemplate: true }, { a: 1, b: 1, c: 1, d: 1 }, tpl), 'ok');
      t.eq('a dotted name', run({ requiredFromTemplate: true, requiredAll: true }, { u: {} }, '{{u.name}}'), ['MISSING_VARIABLE', [{ code: 'MISSING_VARIABLE', name: 'u.name' }]]);
      t.eq('other delimiters', run({ requiredFromTemplate: true, tags: ['<%', '%>'], requiredAll: true }, {}, '<%a%>{{b}}'), ['MISSING_VARIABLE', [{ code: 'MISSING_VARIABLE', name: 'a' }]]);
      t.eq('false is off', run({ requiredFromTemplate: false }, {}, '{{a}}'), 'ok');
      t.eq('the same name twice is one problem', run({ requiredFromTemplate: true, requiredAll: true }, {}, '{{a}}{{a}}')[1].length, 1);
      const bad = (config) => { try { M.render('x', {}, undefined, config); return 'ok'; } catch (e) { return [e.code, e.message]; } };
      t.eq('requiredAll must be a boolean', bad({ requiredAll: 'yes' }), ['INVALID_OPTION', 'mustache: requiredAll must be true or false']);
      t.eq('requiredFromTemplate must be a boolean', bad({ requiredFromTemplate: 1 }), ['INVALID_OPTION', 'mustache: requiredFromTemplate must be true or false']);
      t.eq('the entries are checked first', bad({ required: 'a', requiredAll: 'yes' }), ['INVALID_OPTION', 'mustache: required must be an array of names']);
      t.eq('requiredAll before requiredFromTemplate', bad({ requiredAll: 'yes', requiredFromTemplate: 1 }), ['INVALID_OPTION', 'mustache: requiredAll must be true or false']);
      t.eq('names of the template', M.variablesOf('{{a}}{{{b | trim}}}{{#c}}{{d}}{{/c}}{{a}}{{& e}}{{>p}}{{! f }}{{.}}{{^g}}{{h}}{{/g}}'), ['a', 'b', 'e']);
      t.eq('with filters left off', M.variablesOf('{{ a.b | trim | upper }}'), ['a.b']);
      t.eq('with tags', M.variablesOf('<%a%>{{b}}', ['<%', '%>']), ['a']);
      t.eq('no variables', M.variablesOf('text'), []);
      t.thrown('a template that does not parse', () => M.variablesOf('{{a'), (e) => e.code === 'UNCLOSED_TAG');
    },
    mutant: { file: 'lib/ext/required.js', from: "name !== '.' && !names.includes(name)", to: "name !== '.'" },
  },
  'C5.limits': {
    body: (c, M, t) => {
      const m = M.renderMemo;
      const fresh = () => { m.clear(); m.setLimit(200); m.setTtl(Infinity); m.setClock(); };
      fresh();
      t.eq('the defaults', m.info(), { limit: 200, ttl: Infinity, evictions: 0, expired: 0 });
      m.setLimit(2);
      m('a'); m('b'); m('c');
      t.eq('the oldest was dropped', [m.has('a'), m.has('b'), m.has('c')], [false, true, true]);
      t.eq('counted', [m.info().evictions, m.stats().size, m.info().limit], [1, 2, 2]);
      m('b');
      m('d');
      t.eq('a hit does not renew an entry: the oldest still goes first', [m.has('b'), m.has('c'), m.has('d')], [false, true, true]);
      m.setLimit(1);
      t.eq('lowering the limit drops at once', [m.stats().size, m.info().evictions, m.has('d')], [1, 3, true]);
      m.setLimit(Infinity);
      t.eq('no limit', m.info().limit, Infinity);
      for (const bad of [0, -1, 1.5, '3', NaN, null, undefined]) {
        t.thrown('invalid limit ' + String(bad), () => m.setLimit(bad), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: memo limit must be a whole number of at least 1 or Infinity');
      }
      t.eq('the limit stays after a failed set', m.info().limit, Infinity);
      fresh();
      t.eq('keyOf is a string of the JSON of the arguments', JSON.parse(m.keyOf('{{a}}', { a: 1 }))[1], { a: 1 });
      m('{{a}}', { a: 1 });
      t.ok('has', m.has('{{a}}', { a: 1 }) && !m.has('{{a}}', { a: 2 }));
      t.eq('has is no use', m.stats(), { hits: 0, misses: 1, size: 1 });
      t.ok('drop', m.drop('{{a}}', { a: 1 }) === true && m.drop('{{a}}', { a: 1 }) === false);
      t.eq('a drop is no eviction', [m.stats().size, m.info().evictions], [0, 0]);
      m('{{a}}', { a: 1 });
      t.is('after a drop the call renders again', () => m('{{a}}', { a: 1 }), '1');
      t.eq('and counts', [m.stats().hits, m.stats().misses], [1, 2]);
      t.thrown('a render that throws', () => m('{{a | nope}}', { a: 1 }), (e) => e.code === 'UNKNOWN_FILTER');
      t.thrown('is not remembered, again', () => m('{{a | nope}}', { a: 1 }), (e) => e.code === 'UNKNOWN_FILTER');
      t.eq('counted as misses, nothing stored', [m.stats().misses, m.stats().size], [4, 1]);
      fresh();
      m('x'); m('y');
      t.eq('entries, oldest first', m.entries().map((e) => JSON.parse(e.key)[0]), ['x', 'y']);
      t.eq('clear resets all the counts', (m.setLimit(1), m('z'), m.clear(), [m.stats(), m.info().evictions]), [{ hits: 0, misses: 0, size: 0 }, 0]);
      t.eq('and keeps the settings', m.info().limit, 1);
      fresh();
    },
    mutant: { file: 'lib/ext/render-memo.js', from: 'counts.evictions += 1;', to: '' },
  },
  'C5.ttl': {
    body: (c, M, t) => {
      const m = M.renderMemo;
      m.clear(); m.setLimit(200); m.setTtl(Infinity); m.setClock();
      let now = 1000;
      m.setClock(() => now);
      m.setTtl(50);
      t.eq('ttl is reported', m.info().ttl, 50);
      m('a');
      now = 1049;
      t.ok('still fresh at 49', m.has('a'));
      m('a');
      t.eq('a hit', [m.stats().hits, m.stats().misses], [1, 1]);
      now = 1050;
      t.ok('stale at 50: has says no', !m.has('a'));
      m('a');
      t.eq('a stale entry is a miss and is replaced', [m.stats().hits, m.stats().misses, m.info().expired, m.stats().size], [1, 2, 1, 1]);
      now = 1099;
      t.eq('the new entry is fresh 49 later', (m('a'), m.stats().hits), 2);
      now = 1100;
      m('b');
      t.eq('entries and their age', m.entries().map((e) => e.age), [50, 0]);
      m.setTtl(Infinity);
      now = 99999;
      t.ok('without a ttl entries never go stale', m.has('b'));
      t.is('and hit', () => m('b'), 'b');
      m.setTtl(10);
      t.ok('a shorter ttl applies to old entries', !m.has('b'));
      for (const bad of [0, -5, 1.5, '10', NaN, null, undefined]) {
        t.thrown('invalid ttl ' + String(bad), () => m.setTtl(bad), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: memo ttl must be a whole number of at least 1 or Infinity');
      }
      t.eq('the ttl stays after a failed set', m.info().ttl, 10);
      t.thrown('a clock that is not a function', () => m.setClock(5), (e) => e.code === 'INVALID_OPTION' && e.message === 'mustache: memo clock must be a function');
      t.thrown('null is not a clock', () => m.setClock(null), (e) => e.code === 'INVALID_OPTION');
      m.setClock();
      m.clear();
      m.setTtl(Infinity);
      m('real');
      t.ok('the real clock is back', m.entries()[0].age >= 0 && m.entries()[0].age < 1000);
      m.clear();
    },
    mutant: { file: 'lib/ext/render-memo.js', from: 'const fresh = (entry) => clock() - entry.at < ttl;', to: 'const fresh = (entry) => clock() - entry.at <= ttl;' },
  },
  'C6.format': {
    body: (c, M, t, h) => {
      const dir = h.tmpdir();
      const put = (name, text) => { const f = h.path.join(dir, name); h.fs.writeFileSync(f, text); return f; };
      const OK = put('ok.mustache', '{{a}} {{{b}}} {{#l}}{{x}}{{/l}}');
      const NONE = put('none.mustache', 'plain text');
      const BAD = put('bad.mustache', 'a\n{{#b}}');
      let expected;
      try { M.parse('a\n{{#b}}'); } catch (e) { expected = { code: e.code, message: e.message, line: e.line, column: e.column }; }
      const lint = (...a) => h.node(c.work, ['bin/mustache-lint', ...a]);
      const lines = (r) => r.stdout.trim().split('\n').filter(Boolean);
      const json = (...a) => lines(lint('--format', 'json', ...a)).map((l) => JSON.parse(l));
      t.eq('json, a template that parses', json(OK), [{ file: OK, ok: true }]);
      t.eq('json, a template that does not', json(BAD), [{ file: BAD, ok: false, ...expected }]);
      t.eq('json, in argument order', json(BAD, OK).map((x) => x.file), [BAD, OK]);
      t.eq('json with the variables', json('--vars', OK), [{ file: OK, ok: true, vars: ['a', 'b'] }]);
      t.eq('json with no variables', json('--vars', NONE), [{ file: NONE, ok: true, vars: [] }]);
      t.eq('json: --quiet drops the ok objects only', json('--quiet', OK, BAD).map((x) => x.file), [BAD]);
      t.eq('text with the variables', lines(lint('--vars', OK, NONE)), [OK + ': ok', OK + ': vars a, b', NONE + ': ok', NONE + ': vars (none)']);
      t.eq('text: a failing template has no vars line', lines(lint('--vars', BAD)), [BAD + ': ' + expected.message]);
      t.eq('text summary', lines(lint('--summary', OK, BAD, NONE)).slice(-1), ['3 files, 1 failed']);
      t.eq('summary with all fine', lines(lint('--summary', OK)), [OK + ': ok', '1 files, 0 failed']);
      t.eq('json summary', json('--summary', OK, BAD).slice(-1), [{ summary: { files: 2, failed: 1 } }]);
      t.eq('json summary, even with --quiet', json('--quiet', '--summary', OK), [{ summary: { files: 1, failed: 0 } }]);
      let r = h.node(c.work, ['bin/mustache-lint', '-'], { input: '{{a}}' });
      t.eq('standard input', r.stdout, '<stdin>: ok\n');
      r = h.node(c.work, ['bin/mustache-lint', '--format', 'json', '-', OK], { input: '{{#a}}' });
      t.eq('standard input, failing, and a file', r.stdout.trim().split('\n').map((l) => JSON.parse(l)).map((x) => [x.file, x.ok, x.code]), [['<stdin>', false, 'UNCLOSED_SECTION'], [OK, true, undefined]]);
      r = lint('--format', 'xml', OK);
      t.eq('a format that does not exist', [r.status, r.stderr, r.stdout], [64, 'mustache: invalid --format value "xml"\n', '']);
      r = lint(OK, '--format');
      t.eq('a format without a value', [r.status, r.stderr], [64, 'mustache: option "--format" needs a value\n']);
    },
    mutant: { file: 'bin/mustache-lint', from: "(r.vars.length ? r.vars.join(', ') : '(none)')", to: "r.vars.join(', ')" },
  },
  'C6.scan': {
    body: (c, M, t, h) => {
      const dir = h.tmpdir();
      const put = (name, text) => { const f = h.path.join(dir, name); h.fs.mkdirSync(h.path.dirname(f), { recursive: true }); h.fs.writeFileSync(f, text); return f; };
      put('d/a.mustache', 'a'); put('d/sub/b.mustache', '{{b}}'); put('d/sub/notes.txt', '{{#oops'); put('d/sub/deeper/e.mustache', '{{#e}}'); put('d/z.mustache', 'z');
      h.fs.mkdirSync(h.path.join(dir, 'empty'));
      const lint = (...a) => h.node(c.work, ['bin/mustache-lint', ...a]);
      const lines = (r) => r.stdout.trim().split('\n').filter(Boolean);
      const D = dir + '/d';
      t.eq('--recursive', lines(lint('--recursive', D)).map((l) => l.slice(0, l.indexOf(': '))), [D + '/a.mustache', D + '/sub/b.mustache', D + '/sub/deeper/e.mustache', D + '/z.mustache']);
      t.eq('-r and a trailing slash', lines(lint('-r', D + '/')).length, 4);
      t.eq('only .mustache files', lines(lint('-r', D)).some((l) => l.includes('notes.txt')), false);
      t.eq('an empty directory', lint('-r', dir + '/empty').stdout, '');
      t.eq('files and directories mixed, in argument order', lines(lint('-r', D + '/z.mustache', D + '/sub/deeper')).map((l) => l.slice(0, l.indexOf(': '))), [D + '/z.mustache', D + '/sub/deeper/e.mustache']);
      const r = lint(D);
      t.eq('a directory without --recursive', [r.status, r.stderr], [66, 'mustache: cannot read "' + D + '"\n']);
      const T = put('t.mustache', '<%a%> {{b');
      t.eq('--tags', lines(lint('--tags', '<% %>', T)), [T + ': ok']);
      t.ok('without --tags the same file fails', lines(lint(T))[0].startsWith(T + ': mustache: '));
      for (const bad of ['<%', 'a b c', '<%  %>', '']) {
        const x = lint('--tags', bad, T);
        t.eq('bad --tags ' + JSON.stringify(bad), [x.status, x.stderr, x.stdout], [64, 'mustache: invalid --tags value\n', '']);
      }
      const F1 = put('f1.mustache', '{{a | trim | nope}}'), F2 = put('f2.mustache', '{{#s}}{{x | bogus "a|b"}}{{/s}}');
      const F3 = put('f3.mustache', '{{a | trim}}{{>p}}{{#s | trim}}{{^t}}{{/t}}{{/s | trim}}{{#repeat 2 sep="|"}}x{{/repeat}}');
      t.eq('unknown filters, off by default', lines(lint(F1, F2, F3)), [F1 + ': ok', F2 + ': ok', F3 + ': ok']);
      t.eq('--check-filters', lines(lint('--check-filters', F1, F2, F3)), [F1 + ': mustache: unknown filter "nope"', F2 + ': mustache: unknown filter "bogus"', F3 + ': ok']);
      t.eq('--check-filters in json', lint('--check-filters', '--format', 'json', F1).stdout.trim(), JSON.stringify({ file: F1, ok: false, code: 'UNKNOWN_FILTER', message: 'mustache: unknown filter "nope"' }));
      const R1 = put('r1.mustache', '{{#repeat 2}}x{{/repeat}}'), R2 = put('r2.mustache', '{{#repeat 1}}{{#repeat 1}}x{{/repeat}}{{/repeat}}');
      t.eq('templates with repeat tags', lines(lint(R1, R2)), [R1 + ': ok', R2 + ': mustache: repeat sections cannot nest']);
      let x = lint('--nope', '/no/such/a', '/no/such/b');
      t.eq('an unknown option comes before any file is read', [x.status, x.stderr, x.stdout], [64, 'mustache: unknown option "--nope"\n', '']);
      x = lint('--help');
      t.eq('--help', [x.status, x.stderr, x.stdout.startsWith('usage: mustache-lint [options] <template-file>...\n')], [0, '', true]);
      x = lint('--quiet');
      t.eq('no files', [x.status, x.stdout, x.stderr.startsWith('usage: mustache-lint')], [64, '', true]);
      const A = put('first.mustache', 'x'), B = put('second.mustache', 'y');
      x = lint(A, h.path.join(dir, 'missing.mustache'), B);
      t.eq('an unreadable file stops at once', [x.status, x.stdout, x.stderr], [66, A + ': ok\n', 'mustache: cannot read "' + h.path.join(dir, 'missing.mustache') + '"\n']);
    },
    mutant: { file: 'bin/mustache-lint', from: "name.endsWith('.mustache') ? [full] : []", to: '[full]' },
  },
};

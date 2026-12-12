'use strict';
const { MustacheError } = require('../errors.js');

const escapeRe = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

// every {{#repeat ARGS}} gets its ARGS repeated on the closing tag, so that the parser sees a matching pair
function rewrite(template, tags) {
  const pair = typeof tags === 'string' ? tags.split(/\s+/, 2) : tags;
  if (!Array.isArray(pair) || pair.length !== 2 || !pair.every((x) => typeof x === 'string' && x !== '')) return template;
  const [open, close] = pair;
  const re = new RegExp(escapeRe(open) + '\\s*(?:#\\s*repeat\\s+([\\s\\S]*?)|(/)\\s*repeat)\\s*' + escapeRe(close), 'g');
  let args = null;
  return template.replace(re, (all, a, closing) => {
    if (closing) {
      if (args === null) return all;
      const out = open + '/repeat ' + args + close;
      args = null;
      return out;
    }
    if (args !== null) throw new MustacheError('NESTED_REPEAT', 'repeat sections cannot nest');
    args = a.trim();
    return open + '#repeat ' + args + close;
  });
}

// {{#repeat N}} ... {{/repeat}}, N a whole number or a name; {{#repeat N sep=", "}}; {{@index}} {{@number}} {{@first}} {{@last}} {{@count}}
module.exports = function (Mustache) {
  const W = Mustache.Writer.prototype;
  const parse = W.parse;
  W.parse = function (template, tags) {
    return parse.call(this, typeof template === 'string' ? rewrite(template, tags || Mustache.tags) : template, tags);
  };

  Mustache.registry.hooks.beforeRender.push((ctx) => {
    const c = ctx.config;
    if (c && !Array.isArray(c) && typeof c === 'object' && c.maxRepeat !== undefined && !(Number.isInteger(c.maxRepeat) && c.maxRepeat >= 1)) {
      throw new MustacheError('INVALID_OPTION', 'maxRepeat must be a whole number of at least 1');
    }
  });

  const renderSection = W.renderSection;
  W.renderSection = function (token, context, partials, originalTemplate, config) {
    if (!/^repeat\s/.test(token[1])) return renderSection.call(this, token, context, partials, originalTemplate, config);
    const m = /^repeat\s+(\S+)(?:\s+sep="([^"]*)")?$/.exec(token[1]);
    if (!m) throw new MustacheError('INVALID_REPEAT', 'invalid repeat tag "' + token[1].slice(7) + '"');
    const n = /^\d+$/.test(m[1]) ? Number(m[1]) : context.lookup(m[1]);
    if (!Number.isInteger(n) || n < 0) throw new MustacheError('INVALID_REPEAT', 'invalid repeat count "' + m[1] + '"');
    const cur = Mustache.registry.current;
    const max = (cur && !Array.isArray(cur) && cur.maxRepeat) || 1000;
    if (n > max) throw new MustacheError('REPEAT_LIMIT', 'repeat count ' + n + ' is over the limit ' + max);
    const parts = [];
    for (let i = 0; i < n; i++) {
      const loop = { '@index': i, '@number': i + 1, '@first': i === 0, '@last': i === n - 1, '@count': n,
        '@remaining': n - i - 1, '@odd': (i + 1) % 2 === 1, '@even': (i + 1) % 2 === 0, '@middle': i > 0 && i < n - 1 };
      const inner = context.push(loop);
      inner.cache['.'] = context.view;
      parts.push(this.renderTokens(token[4], inner, partials, originalTemplate, config));
    }
    return parts.join(m[2] || '');
  };
};

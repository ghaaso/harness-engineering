'use strict';
const { MustacheError } = require('../errors.js');
const { options, ignored } = require('./_strict.js');

// config.strict: true, or { variables, sections, partials, ignore }; undefined values, sections and missing partials are errors
module.exports = function (Mustache) {
  const W = Mustache.Writer.prototype;
  const texts = [];
  let collector = null;

  Mustache.registry.hooks.beforeRender.push((ctx) => {
    const c = ctx.config;
    if (c && !Array.isArray(c) && typeof c === 'object') options(c.strict);
  });
  const active = () => {
    const cur = Mustache.registry.current;
    return cur && !Array.isArray(cur) ? options(cur.strict) : null;
  };
  function problem(opts, code, name, message, token) {
    if (ignored(opts, name)) return;
    const head = (texts[texts.length - 1] || '').slice(0, token[2]);
    const where = { line: head.split('\n').length, column: head.length - head.lastIndexOf('\n') };
    if (collector) collector.push({ code, name, line: where.line, column: where.column });
    else throw new MustacheError(code, message, where);
  }

  const renderTokens = W.renderTokens;
  W.renderTokens = function (tokens, context, partials, originalTemplate, config) {
    texts.push(originalTemplate);
    try {
      return renderTokens.call(this, tokens, context, partials, originalTemplate, config);
    } finally {
      texts.pop();
    }
  };
  for (const method of ['escapedValue', 'unescapedValue']) {
    const original = W[method];
    W[method] = function (token, context, config) {
      const opts = active();
      if (!opts || !opts.variables) return original.call(this, token, context, config);
      const name = token[1].split('|')[0].trim();
      const value = context.lookup(token[1]);
      if (value === undefined) problem(opts, 'UNDEFINED_VARIABLE', name, 'undefined variable "' + name + '"', token);
      const once = Object.create(context);
      once.lookup = () => value;
      return original.call(this, token, once, config);
    };
  }
  for (const method of ['renderSection', 'renderInverted']) {
    const original = W[method];
    W[method] = function (token, context, ...rest) {
      const opts = active();
      if (!opts || !opts.sections) return original.call(this, token, context, ...rest);
      const name = token[1].split('|')[0].trim();
      const value = context.lookup(token[1]);
      if (value === undefined) problem(opts, 'UNDEFINED_SECTION', name, 'undefined section "' + name + '"', token);
      const once = Object.create(context);
      once.lookup = () => value;
      return original.call(this, token, once, ...rest);
    };
  }
  const renderPartial = W.renderPartial;
  W.renderPartial = function (token, context, partials, config) {
    const opts = active();
    if (opts && opts.partials) {
      const text = typeof partials === 'function' ? partials(token[1]) : partials ? partials[token[1]] : undefined;
      if (text == null) problem(opts, 'MISSING_PARTIAL', token[1], 'missing partial "' + token[1] + '"', token);
    }
    return renderPartial.call(this, token, context, partials, config);
  };

  // a dry run: every problem of a render with all checks on, as { code, name, line, column }, and the render's output is dropped
  Mustache.problems = function (template, view, partials, config) {
    const found = [];
    collector = found;
    try {
      Mustache.render(template, view, partials, Object.assign({}, config, { strict: { variables: true, sections: true, partials: true, ignore: (config && config.strict && config.strict.ignore) || [] } }));
    } finally {
      collector = null;
    }
    return found;
  };
};

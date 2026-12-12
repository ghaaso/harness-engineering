'use strict';
const { MustacheError } = require('../errors.js');

// {{a ?? b ?? text}}: the first truthy value among the names, else the text as it is written
module.exports = function (Mustache) {
  const truthy = (v) => !(v == null || v === false || v === 0 || v === '' || Number.isNaN(v) || (Array.isArray(v) && v.length === 0));
  const markerOf = () => {
    const cur = Mustache.registry.current;
    return (cur && !Array.isArray(cur) && cur.fallbackMarker) || '??';
  };

  Mustache.registry.hooks.beforeRender.push((ctx) => {
    const c = ctx.config;
    if (c && !Array.isArray(c) && typeof c === 'object' && c.fallbackMarker !== undefined && !(typeof c.fallbackMarker === 'string' && /^[?!:~=]{2,4}$/.test(c.fallbackMarker))) {
      throw new MustacheError('INVALID_OPTION', 'invalid fallbackMarker');
    }
  });

  // the fallback tags of a template: { names, text, line, raw }, in the order of the text, those inside sections too
  Mustache.fallbacksOf = function (template, tags, marker = '??') {
    const found = [];
    const walk = (tokens) => {
      for (const t of tokens) {
        if ((t[0] === 'name' || t[0] === '&') && t[1].indexOf(marker) >= 0) {
          const parts = t[1].split(marker).map((x) => x.trim());
          found.push({ names: parts.slice(0, -1), text: parts[parts.length - 1], line: template.slice(0, t[2]).split('\n').length, raw: t[0] === '&' });
        }
        if (Array.isArray(t[4])) walk(t[4]);
      }
    };
    walk(Mustache.parse(template, tags));
    return found;
  };

  for (const method of ['escapedValue', 'unescapedValue']) {
    const original = Mustache.Writer.prototype[method];
    Mustache.Writer.prototype[method] = function (token, context, config) {
      const marker = markerOf();
      if (token[1].indexOf(marker) < 0) return original.call(this, token, context, config);
      const parts = token[1].split(marker).map((s) => s.trim());
      const text = parts.pop();
      for (const name of parts) {
        if (name === '') throw new MustacheError('INVALID_TAG', 'invalid ' + marker + ' tag "' + token[1].trim() + '"');
        const value = context.lookup(name);
        if (truthy(value)) {
          const once = Object.create(context);
          once.lookup = () => value;
          return original.call(this, token, once, config);
        }
      }
      return text;
    };
  }
};

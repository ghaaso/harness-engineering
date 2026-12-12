'use strict';
const { options, escape, unescape } = require('./_json.js');

// config.mode 'json': {{x}} is safe inside a JSON string literal; config.jsonOptions { ascii, slash, html, controls }
module.exports = function (Mustache) {
  Mustache.registry.escapers.json = (v) => escape(v, options((Mustache.registry.current || {}).jsonOptions));
  Mustache.registry.hooks.beforeRender.push((ctx) => {
    const c = ctx.config;
    if (c && typeof c === 'object' && !Array.isArray(c) && c.mode === 'json') options(c.jsonOptions);
  });
  Mustache.json = { escape: (value, opts) => escape(value, options(opts)), unescape };
  const flags = (list) => options(Object.fromEntries(list.filter((x) => ['ascii', 'slash', 'html', 'controls'].includes(x)).map((x) => [x, true])));
  Mustache.registry.filters.jsonescape = (v, ...list) => escape(v, flags(list));
  Mustache.registry.filters.jsonquote = (v, ...list) => '"' + escape(v, flags(list)) + '"';
};

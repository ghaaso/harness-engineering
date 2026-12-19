'use strict';
const { options, quote } = require('./_shell.js');

// config.mode 'shell': {{x}} becomes one shell word; config.shellOptions { style, safe }; filters shquote and shwords; Mustache.shell.quote
module.exports = function (Mustache) {
  Mustache.registry.escapers.shell = (v) => quote(v, options((Mustache.registry.current || {}).shellOptions));
  Mustache.registry.hooks.beforeRender.push((ctx) => {
    const c = ctx.config;
    if (c && typeof c === 'object' && !Array.isArray(c) && c.mode === 'shell') options(c.shellOptions);
  });
  Mustache.shell = { quote: (value, opts) => quote(value, options(opts)) };
  const flags = (list) => {
    const opts = {};
    for (const word of list) {
      if (word === 'safe') opts.safe = true;
      else if (['single', 'double', 'ansi'].includes(word)) opts.style = word;
    }
    return options(opts);
  };
  Mustache.registry.filters.shquote = (v, ...list) => quote(v, flags(list));
  Mustache.registry.filters.shwords = (v, ...list) => (Array.isArray(v) ? v.map((x) => quote(x, flags(list))).join(' ') : quote(v, flags(list)));
};

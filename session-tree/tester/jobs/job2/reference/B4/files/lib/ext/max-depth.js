'use strict';
const { MustacheError } = require('../errors.js');

// config.maxDepth: sections and partials may nest at most this deep
module.exports = function (Mustache) {
  let depth = 0;
  Mustache.registry.hooks.beforeRender.push((ctx) => {
    const c = ctx.config;
    if (c && !Array.isArray(c) && typeof c === 'object' && c.maxDepth !== undefined && !(Number.isInteger(c.maxDepth) && c.maxDepth >= 1)) {
      throw new MustacheError('INVALID_OPTION', 'maxDepth must be a whole number of at least 1');
    }
  });
  for (const method of ['renderSection', 'renderPartial']) {
    const original = Mustache.Writer.prototype[method];
    Mustache.Writer.prototype[method] = function (...args) {
      const cur = Mustache.registry.current;
      const limit = cur && cur.maxDepth;
      if (!limit) return original.apply(this, args);
      depth += 1;
      try {
        if (depth > limit) throw new MustacheError('DEPTH_EXCEEDED', 'nesting deeper than ' + limit);
        return original.apply(this, args);
      } finally {
        depth -= 1;
      }
    };
  }
};

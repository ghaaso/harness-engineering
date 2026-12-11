'use strict';
const { MustacheError } = require('../errors.js');

// config.required: names the view must provide (undefined counts as missing)
module.exports = function (Mustache) {
  Mustache.registry.hooks.beforeRender.push((ctx) => {
    const c = ctx.config;
    if (!c || Array.isArray(c) || typeof c !== 'object' || !('required' in c)) return;
    if (!Array.isArray(c.required) || c.required.some((n) => typeof n !== 'string')) {
      throw new MustacheError('INVALID_OPTION', 'required must be an array of names');
    }
    const view = ctx.view instanceof Mustache.Context ? ctx.view : new Mustache.Context(ctx.view);
    for (const name of c.required) {
      if (view.lookup(name) === undefined) throw new MustacheError('MISSING_VARIABLE', 'missing required variable "' + name + '"');
    }
  });
};

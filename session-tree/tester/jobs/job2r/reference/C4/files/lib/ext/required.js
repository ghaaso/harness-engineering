'use strict';
const { MustacheError } = require('../errors.js');
const { entries, check } = require('./_required.js');

// config.required: names (or { name, type, optional } and { oneOf }) the view must provide (undefined counts as missing)
module.exports = function (Mustache) {
  // the names of the variable tags at the top level of a template, in order of first appearance, filters left off
  Mustache.variablesOf = function (template, tags) {
    const names = [];
    for (const token of Mustache.parse(template, tags)) {
      if (token[0] !== 'name' && token[0] !== '&') continue;
      const name = token[1].split('|')[0].trim();
      if (name !== '' && name !== '.' && !names.includes(name)) names.push(name);
    }
    return names;
  };

  Mustache.registry.hooks.beforeRender.push((ctx) => {
    const c = ctx.config;
    if (!c || Array.isArray(c) || typeof c !== 'object') return;
    const list = entries(c.required);
    for (const key of ['requiredAll', 'requiredFromTemplate']) {
      if (c[key] !== undefined && typeof c[key] !== 'boolean') throw new MustacheError('INVALID_OPTION', key + ' must be true or false');
    }
    if (c.requiredFromTemplate === true) for (const name of Mustache.variablesOf(ctx.template, c.tags)) list.push({ name });
    if (!list.length) return;
    const view = ctx.view instanceof Mustache.Context ? ctx.view : new Mustache.Context(ctx.view);
    const problems = check(list, (name) => view.lookup(name));
    if (!problems.length) return;
    const first = problems[0];
    const error = new MustacheError(first.code, first.message);
    if (c.requiredAll === true) error.problems = problems.map(({ code, name }) => ({ code, name }));
    throw error;
  });
};

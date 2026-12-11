'use strict';
const Mustache = require('../mustache.js');
const { MustacheError } = require('./errors.js');

const registry = {
  filters: { trim: (v) => String(v).trim() },
  escapers: { html: Mustache.escape },
  hooks: { beforeRender: [], afterRender: [] },
  current: null,
};
Mustache.registry = registry;

const lookup = Mustache.Context.prototype.lookup;
Mustache.Context.prototype.lookup = function (name) {
  if (typeof name !== 'string' || name.indexOf('|') < 0) return lookup.call(this, name);
  const parts = name.split('|').map((s) => s.trim());
  let value = lookup.call(this, parts[0]);
  for (const part of parts.slice(1)) {
    const [fname, ...args] = part.split(/\s+/);
    const fn = registry.filters[fname];
    if (!fn) throw new MustacheError('UNKNOWN_FILTER', 'unknown filter "' + fname + '"');
    if (value != null) value = fn(value, ...args);
  }
  return value;
};

const render = Mustache.render;
Mustache.render = function (template, view, partials, config) {
  const ctx = { template, view, partials, config, output: undefined };
  for (const hook of registry.hooks.beforeRender) hook(ctx);
  let cfg = ctx.config;
  const isObj = cfg && !Array.isArray(cfg) && typeof cfg === 'object';
  if (isObj && cfg.mode !== undefined) {
    const escape = registry.escapers[cfg.mode];
    if (!escape) throw new MustacheError('UNKNOWN_MODE', 'unknown mode "' + cfg.mode + '"');
    cfg = Object.assign({}, cfg, { escape });
  }
  const previous = registry.current;
  registry.current = isObj ? cfg : {};
  try {
    ctx.output = render.call(Mustache, ctx.template, ctx.view, ctx.partials, cfg);
  } finally {
    registry.current = previous;
  }
  for (const hook of registry.hooks.afterRender) hook(ctx);
  return ctx.output;
};

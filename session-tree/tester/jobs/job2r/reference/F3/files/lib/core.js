'use strict';
const Mustache = require('../mustache.js');
const { MustacheError } = require('./errors.js');
const { splitPipes, words } = require('./args.js');

const has = (o, k) => Object.prototype.hasOwnProperty.call(o, k);
const NAME = /^[A-Za-z_][A-Za-z0-9_-]*$/;
const table = (entries) => Object.assign(Object.create(null), entries);

const registry = {
  filters: table({ trim: (v) => String(v).trim() }),
  escapers: table({ html: Mustache.escape }),
  hooks: { beforeRender: [], afterRender: [] },
  current: null,
};
Mustache.registry = registry;

// registry.defineFilter(name, fn[, { replace }]) and registry.defineMode(name, fn[, { replace }]) return the registry
function define(label, key) {
  return (name, fn, options) => {
    if (typeof name !== 'string' || !NAME.test(name)) throw new MustacheError('INVALID_NAME', 'invalid ' + label + ' name "' + name + '"');
    if (typeof fn !== 'function') throw new MustacheError('INVALID_FUNCTION', label + ' "' + name + '" must be a function');
    if (has(registry[key], name) && !(options && options.replace === true)) throw new MustacheError('ALREADY_DEFINED', label + ' "' + name + '" is already defined');
    registry[key][name] = fn;
    return registry;
  };
}
registry.defineFilter = define('filter', 'filters');
registry.defineMode = define('mode', 'escapers');
registry.filterNames = () => Object.keys(registry.filters).sort();
registry.modeNames = () => Object.keys(registry.escapers).sort();

const lookup = Mustache.Context.prototype.lookup;
Mustache.Context.prototype.lookup = function (name) {
  if (typeof name !== 'string' || name.indexOf('|') < 0) return lookup.call(this, name);
  const parts = splitPipes(name);
  let value = lookup.call(this, parts[0].trim());
  for (const part of parts.slice(1)) {
    const [fname, ...args] = words(part);
    if (fname === undefined || !has(registry.filters, fname)) throw new MustacheError('UNKNOWN_FILTER', 'unknown filter "' + (fname === undefined ? '' : fname) + '"');
    if (value != null) value = registry.filters[fname](value, ...args);
  }
  return value;
};

// errors of the vendored parser become MustacheErrors with the line and column of the offset in their message
const PARSE_CODES = [[/^Unclosed tag at (\d+)/, 'UNCLOSED_TAG'], [/^Unopened section .* at (\d+)$/, 'UNOPENED_SECTION'],
  [/^Unclosed section .* at (\d+)$/, 'UNCLOSED_SECTION'], [/^Invalid tags: /, 'INVALID_TAGS']];
const parse = Mustache.Writer.prototype.parse;
Mustache.Writer.prototype.parse = function (template, tags) {
  try {
    return parse.call(this, template, tags);
  } catch (e) {
    if (e instanceof MustacheError || !(e instanceof Error)) throw e;
    const hit = PARSE_CODES.find(([re]) => re.test(e.message));
    const at = hit && hit[0].exec(e.message)[1];
    if (at === undefined) throw new MustacheError(hit ? hit[1] : 'PARSE_ERROR', e.message, { cause: e });
    const head = template.slice(0, Math.min(Number(at), template.length));
    throw new MustacheError(hit[1], e.message, { cause: e, line: head.split('\n').length, column: head.length - head.lastIndexOf('\n') });
  }
};

const render = Mustache.render;
Mustache.render = function (template, view, partials, config) {
  const ctx = { template, view, partials, config, output: undefined };
  if (typeof template !== 'string') throw new MustacheError('INVALID_TEMPLATE', 'invalid template: expected a string, got ' + (Array.isArray(template) ? 'array' : typeof template));
  for (const hook of registry.hooks.beforeRender) hook(ctx);
  let cfg = ctx.config;
  const isObj = cfg && !Array.isArray(cfg) && typeof cfg === 'object';
  if (isObj && cfg.mode !== undefined) {
    if (!has(registry.escapers, cfg.mode)) throw new MustacheError('UNKNOWN_MODE', 'unknown mode "' + cfg.mode + '"');
    if (typeof cfg.escape !== 'function') cfg = Object.assign({}, cfg, { escape: registry.escapers[cfg.mode] });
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

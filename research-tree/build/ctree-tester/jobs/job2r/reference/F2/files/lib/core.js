'use strict';
const Mustache = require('../mustache.js');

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
    if (typeof name !== 'string' || !NAME.test(name)) throw new Error('mustache: invalid ' + label + ' name "' + name + '"');
    if (typeof fn !== 'function') throw new Error('mustache: ' + label + ' "' + name + '" must be a function');
    if (has(registry[key], name) && !(options && options.replace === true)) throw new Error('mustache: ' + label + ' "' + name + '" is already defined');
    registry[key][name] = fn;
    return registry;
  };
}
registry.defineFilter = define('filter', 'filters');
registry.defineMode = define('mode', 'escapers');
registry.filterNames = () => Object.keys(registry.filters).sort();
registry.modeNames = () => Object.keys(registry.escapers).sort();

// split a tag's text at the "|" signs that are not inside double quotes
function splitPipes(text) {
  const parts = [];
  let cur = '';
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (quoted && ch === '\\') { cur += ch + (text[++i] || ''); continue; }
    if (ch === '"') quoted = !quoted;
    if (ch === '|' && !quoted) { parts.push(cur); cur = ''; continue; }
    cur += ch;
  }
  parts.push(cur);
  return parts;
}

// the words of one filter part; a word may hold double-quoted text with spaces, \" and \\
function words(part) {
  const out = [];
  let i = 0;
  while (i < part.length) {
    if (/\s/.test(part[i])) { i++; continue; }
    let word = '';
    while (i < part.length && !/\s/.test(part[i])) {
      if (part[i] !== '"') { word += part[i++]; continue; }
      i++;
      while (i < part.length && part[i] !== '"') {
        if (part[i] === '\\' && i + 1 < part.length) i++;
        word += part[i++];
      }
      if (part[i] !== '"') throw new Error('mustache: unterminated quote in filter arguments');
      i++;
    }
    out.push(word);
  }
  return out;
}

const lookup = Mustache.Context.prototype.lookup;
Mustache.Context.prototype.lookup = function (name) {
  if (typeof name !== 'string' || name.indexOf('|') < 0) return lookup.call(this, name);
  const parts = splitPipes(name);
  let value = lookup.call(this, parts[0].trim());
  for (const part of parts.slice(1)) {
    const [fname, ...args] = words(part);
    if (fname === undefined || !has(registry.filters, fname)) throw new Error('mustache: unknown filter "' + (fname === undefined ? '' : fname) + '"');
    if (value != null) value = registry.filters[fname](value, ...args);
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
    if (!has(registry.escapers, cfg.mode)) throw new Error('mustache: unknown mode "' + cfg.mode + '"');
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

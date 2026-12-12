'use strict';
const { MustacheError } = require('../errors.js');

// Mustache.compile(template[, config]): a memoised render function for one template and config (100 kept, least recently used dropped)
module.exports = function (Mustache) {
  let limit = 100;
  const memo = new Map();
  const counts = { hits: 0, misses: 0, evictions: 0 };
  const keyOf = (template, config) => {
    let cacheable = true;
    const key = JSON.stringify([template, config], (k, v) => {
      if (typeof v === 'function') cacheable = false;
      return v;
    });
    return cacheable ? key : null;
  };
  const touch = (key) => {
    const entry = memo.get(key);
    memo.delete(key);
    memo.set(key, entry);
  };
  const trim = () => {
    while (memo.size > limit) {
      memo.delete(memo.keys().next().value);
      counts.evictions += 1;
    }
  };

  Mustache.compile = function compile(template, config) {
    if (typeof template !== 'string') throw new MustacheError('INVALID_TEMPLATE', 'invalid template: expected a string, got ' + (Array.isArray(template) ? 'array' : typeof template));
    const key = keyOf(template, config);
    if (key !== null && memo.has(key)) {
      counts.hits += 1;
      touch(key);
      return memo.get(key).fn;
    }
    Mustache.parse(template, Array.isArray(config) ? config : config && config.tags);
    counts.misses += 1;
    const entry = { template, config };
    const fn = (view, partials) => {
      if (key !== null && memo.get(key) === entry) touch(key);
      return Mustache.render(template, view, partials, config);
    };
    fn.template = template;
    fn.config = config;
    entry.fn = fn;
    if (key !== null) {
      memo.set(key, entry);
      trim();
    }
    return fn;
  };
  Mustache.compile.size = () => memo.size;
  Mustache.compile.clear = () => memo.clear();
  Mustache.compile.stats = (reset) => {
    const snapshot = { hits: counts.hits, misses: counts.misses, evictions: counts.evictions, size: memo.size };
    if (reset === true) counts.hits = counts.misses = counts.evictions = 0;
    return snapshot;
  };
  Mustache.compile.has = (template, config) => memo.has(keyOf(template, config));
  Mustache.compile.keys = () => [...memo.values()].map((e) => ({ template: e.template, config: e.config }));
  Mustache.compile.drop = (template, config) => memo.delete(keyOf(template, config));
  // compile.warm([template | [template, config], ...]) compiles each and returns the functions in the same order
  Mustache.compile.warm = (list) => {
    if (!Array.isArray(list)) throw new MustacheError('INVALID_OPTION', 'compile.warm needs an array of templates');
    return list.map((item) => (Array.isArray(item) ? Mustache.compile(item[0], item[1]) : Mustache.compile(item)));
  };
  Mustache.compile.limit = () => limit;
  Mustache.compile.setLimit = (n) => {
    if (n !== Infinity && !(Number.isInteger(n) && n >= 1)) throw new MustacheError('INVALID_OPTION', 'compile limit must be a whole number of at least 1 or Infinity');
    limit = n;
    trim();
  };
};

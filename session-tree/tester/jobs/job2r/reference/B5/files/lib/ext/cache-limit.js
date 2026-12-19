'use strict';
const { MustacheError } = require('../errors.js');

const wholeOrInfinity = (n) => n === Infinity || (Number.isInteger(n) && n >= 1);

// the parsed-template cache, bounded by count (setCacheLimit) and by characters of key (setCacheMaxChars), least recently used dropped
module.exports = function (Mustache) {
  let limit = Infinity;
  let maxChars = Infinity;
  let policy = 'lru';
  let chars = 0;
  const map = new Map();
  const counts = { hits: 0, misses: 0, evictions: 0 };
  const keyOf = (template, tags) => template + ':' + (tags || Mustache.tags).join(':');
  const remove = (key) => {
    if (!map.has(key)) return false;
    chars -= key.length;
    return map.delete(key);
  };
  const trim = () => {
    while (map.size > limit || chars > maxChars) {
      remove(map.keys().next().value);
      counts.evictions += 1;
    }
  };
  const cache = {
    get(key) {
      if (!map.has(key)) {
        counts.misses += 1;
        return undefined;
      }
      counts.hits += 1;
      const v = map.get(key);
      if (policy === 'lru') {
        map.delete(key);
        map.set(key, v);
      }
      return v;
    },
    set(key, value) {
      if (map.has(key)) remove(key);
      if (key.length > maxChars) return;
      map.set(key, value);
      chars += key.length;
      trim();
    },
    clear() { map.clear(); chars = 0; },
  };
  Mustache.templateCache = cache;
  Mustache.setCacheLimit = function (n) {
    if (!wholeOrInfinity(n)) throw new MustacheError('INVALID_OPTION', 'cache limit must be a whole number of at least 1 or Infinity');
    limit = n;
    trim();
  };
  Mustache.setCacheMaxChars = function (n) {
    if (!wholeOrInfinity(n)) throw new MustacheError('INVALID_OPTION', 'cache size must be a whole number of at least 1 or Infinity');
    maxChars = n;
    trim();
  };
  Mustache.setCachePolicy = function (p) {
    if (p !== 'lru' && p !== 'fifo') throw new MustacheError('INVALID_OPTION', 'cache policy must be "lru" or "fifo"');
    policy = p;
  };
  Mustache.cacheSize = () => map.size;
  Mustache.cacheStats = (reset) => {
    const snapshot = { hits: counts.hits, misses: counts.misses, evictions: counts.evictions, size: map.size, chars, limit, maxChars, policy };
    if (reset === true) counts.hits = counts.misses = counts.evictions = 0;
    return snapshot;
  };
  Mustache.cacheKeys = () => [...map.keys()];
  Mustache.cacheHas = (template, tags) => map.has(keyOf(template, tags));
  Mustache.cacheDrop = (template, tags) => remove(keyOf(template, tags));
  Mustache.cacheWarm = (templates, tags) => {
    if (!Array.isArray(templates) || templates.some((t) => typeof t !== 'string')) throw new MustacheError('INVALID_OPTION', 'cacheWarm needs an array of templates');
    let added = 0;
    for (const template of templates) {
      if (!map.has(keyOf(template, tags))) added += 1;
      Mustache.parse(template, tags);
    }
    return added;
  };
};

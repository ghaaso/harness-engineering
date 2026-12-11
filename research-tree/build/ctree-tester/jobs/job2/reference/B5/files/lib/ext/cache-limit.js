'use strict';
const { MustacheError } = require('../errors.js');

// Mustache.setCacheLimit(n) bounds the parsed-template cache (least recently used dropped); Mustache.cacheSize()
module.exports = function (Mustache) {
  let limit = Infinity;
  const map = new Map();
  const cache = {
    get(key) {
      if (!map.has(key)) return undefined;
      const v = map.get(key);
      map.delete(key);
      map.set(key, v);
      return v;
    },
    set(key, value) {
      map.delete(key);
      map.set(key, value);
      while (map.size > limit) map.delete(map.keys().next().value);
    },
    clear() { map.clear(); },
  };
  Mustache.templateCache = cache;
  Mustache.setCacheLimit = function (n) {
    if (n !== Infinity && !(Number.isInteger(n) && n >= 1)) throw new MustacheError('INVALID_OPTION', 'cache limit must be a whole number of at least 1 or Infinity');
    limit = n;
    while (map.size > limit) map.delete(map.keys().next().value);
  };
  Mustache.cacheSize = () => map.size;
};

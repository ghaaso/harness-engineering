'use strict';
const { MustacheError } = require('../errors.js');

const wholeOrInfinity = (n) => n === Infinity || (Number.isInteger(n) && n >= 1);

// Mustache.renderMemo(template, view, partials, config): remembers outputs (200 at most, oldest dropped; optional time to live)
module.exports = function (Mustache) {
  let limit = 200;
  let ttl = Infinity;
  let clock = Date.now;
  const memo = new Map();
  const counts = { hits: 0, misses: 0, evictions: 0, expired: 0 };
  const keyOf = (template, view, partials, config) => {
    let cacheable = true;
    const key = JSON.stringify([template, view, partials, config], (k, v) => {
      if (typeof v === 'function') cacheable = false;
      return v;
    });
    return cacheable ? key : null;
  };
  const trim = () => {
    while (memo.size > limit) {
      memo.delete(memo.keys().next().value);
      counts.evictions += 1;
    }
  };
  const fresh = (entry) => clock() - entry.at < ttl;

  Mustache.renderMemo = function renderMemo(template, view, partials, config) {
    const key = keyOf(template, view, partials, config);
    if (key !== null && memo.has(key)) {
      const entry = memo.get(key);
      if (fresh(entry)) {
        counts.hits += 1;
        return entry.out;
      }
      memo.delete(key);
      counts.expired += 1;
    }
    counts.misses += 1;
    const out = Mustache.render(template, view, partials, config);
    if (key !== null) {
      memo.set(key, { out, at: clock() });
      trim();
    }
    return out;
  };
  Mustache.renderMemo.stats = () => ({ hits: counts.hits, misses: counts.misses, size: memo.size });
  Mustache.renderMemo.clear = () => { memo.clear(); counts.hits = counts.misses = counts.evictions = counts.expired = 0; };
  Mustache.renderMemo.info = () => ({ limit, ttl, evictions: counts.evictions, expired: counts.expired });
  Mustache.renderMemo.setLimit = (n) => {
    if (!wholeOrInfinity(n)) throw new MustacheError('INVALID_OPTION', 'memo limit must be a whole number of at least 1 or Infinity');
    limit = n;
    trim();
  };
  Mustache.renderMemo.setTtl = (ms) => {
    if (!wholeOrInfinity(ms)) throw new MustacheError('INVALID_OPTION', 'memo ttl must be a whole number of at least 1 or Infinity');
    ttl = ms;
  };
  Mustache.renderMemo.setClock = (fn) => {
    if (fn !== undefined && typeof fn !== 'function') throw new MustacheError('INVALID_OPTION', 'memo clock must be a function');
    clock = fn || Date.now;
  };
  Mustache.renderMemo.keyOf = keyOf;
  Mustache.renderMemo.has = (...args) => {
    const key = keyOf(...args);
    return key !== null && memo.has(key) && fresh(memo.get(key));
  };
  Mustache.renderMemo.drop = (...args) => {
    const key = keyOf(...args);
    return key !== null && memo.delete(key);
  };
  Mustache.renderMemo.entries = () => [...memo].map(([key, entry]) => ({ key, age: clock() - entry.at }));
};

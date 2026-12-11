'use strict';

// Mustache.renderMemo(template, view, partials, config): remembers outputs (200 at most, oldest dropped)
module.exports = function (Mustache) {
  const LIMIT = 200;
  const memo = new Map();
  const stats = { hits: 0, misses: 0 };
  Mustache.renderMemo = function renderMemo(template, view, partials, config) {
    let cacheable = true;
    const key = JSON.stringify([template, view, partials, config], (k, v) => {
      if (typeof v === 'function') cacheable = false;
      return v;
    });
    if (cacheable && memo.has(key)) {
      stats.hits += 1;
      return memo.get(key);
    }
    stats.misses += 1;
    const out = Mustache.render(template, view, partials, config);
    if (cacheable) {
      memo.set(key, out);
      if (memo.size > LIMIT) memo.delete(memo.keys().next().value);
    }
    return out;
  };
  Mustache.renderMemo.stats = () => ({ hits: stats.hits, misses: stats.misses, size: memo.size });
  Mustache.renderMemo.clear = () => { memo.clear(); stats.hits = 0; stats.misses = 0; };
};

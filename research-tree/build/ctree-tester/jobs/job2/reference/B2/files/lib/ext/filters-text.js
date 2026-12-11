'use strict';

module.exports = function (Mustache) {
  const f = Mustache.registry.filters;
  f.truncate = (v, n) => {
    const s = String(v);
    const max = Number(n);
    if (!Number.isInteger(max) || max < 1 || s.length <= max) return s;
    return s.slice(0, max - 1) + '…';
  };
  f.slug = (v) => String(v).toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');
};

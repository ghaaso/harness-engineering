'use strict';

module.exports = function (Mustache) {
  const f = Mustache.registry.filters;
  f.join = (v, sep) => {
    if (!Array.isArray(v)) return String(v);
    return v.join(sep === undefined ? ',' : sep === 'space' ? ' ' : sep);
  };
  // json [N]: compact, or indented by N spaces when N is a whole number from 1 to 10
  f.json = (v, n) => JSON.stringify(v, null, /^([1-9]|10)$/.test(n) ? Number(n) : undefined);
};

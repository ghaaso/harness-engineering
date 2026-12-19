'use strict';

module.exports = function (Mustache) {
  const f = Mustache.registry.filters;
  f.join = (v, sep) => {
    if (!Array.isArray(v)) return String(v);
    return v.join(sep === undefined ? ',' : sep === 'space' ? ' ' : sep);
  };
  f.json = (v) => JSON.stringify(v);
};

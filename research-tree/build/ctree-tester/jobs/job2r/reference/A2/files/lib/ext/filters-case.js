'use strict';

module.exports = function (Mustache) {
  const f = Mustache.registry.filters;
  f.upper = (v) => String(v).toUpperCase();
  f.lower = (v) => String(v).toLowerCase();
  f.capitalize = (v) => {
    const s = String(v);
    return s.charAt(0).toUpperCase() + s.slice(1).toLowerCase();
  };
};

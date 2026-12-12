'use strict';

// filters for arrays and objects: first, last, length, sort, uniq, flip, keys, values, pick, sum, min, max, get
module.exports = function (Mustache) {
  const f = Mustache.registry.filters;
  const isObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);
  const count = (n) => (/^\d+$/.test(n) ? Number(n) : null);
  const num = (items) => items.map((x) => (x === null || x === '' || typeof x === 'boolean' ? NaN : Number(x))).filter(Number.isFinite);
  const compare = (a, b) => (typeof a === 'number' && typeof b === 'number' ? a - b : String(a) < String(b) ? -1 : String(a) > String(b) ? 1 : 0);

  f.first = (v, n) => {
    if (typeof v !== 'string' && !Array.isArray(v)) return v;
    return n === undefined || count(n) === null ? (Array.isArray(v) ? v[0] : v.charAt(0)) : v.slice(0, count(n));
  };
  f.last = (v, n) => {
    if (typeof v !== 'string' && !Array.isArray(v)) return v;
    if (n === undefined || count(n) === null) return Array.isArray(v) ? v[v.length - 1] : v.charAt(v.length - 1);
    return count(n) === 0 ? v.slice(0, 0) : v.slice(-count(n));
  };
  f.length = (v) => (Array.isArray(v) || typeof v === 'string' ? v.length : isObject(v) ? Object.keys(v).length : String(v).length);
  f.sort = (v, ...args) => {
    if (!Array.isArray(v)) return v;
    const by = args.indexOf('by') >= 0 ? args[args.indexOf('by') + 1] : undefined;
    const key = (x) => (by === undefined ? x : isObject(x) && Object.prototype.hasOwnProperty.call(x, by) ? x[by] : undefined);
    const present = v.filter((x) => key(x) !== undefined);
    const missing = v.filter((x) => key(x) === undefined);
    const allNumbers = present.every((x) => typeof key(x) === 'number');
    present.sort((a, b) => (allNumbers ? key(a) - key(b) : compare(String(key(a)), String(key(b)))));
    if (args.includes('desc')) present.reverse();
    return present.concat(missing);
  };
  f.uniq = (v) => (Array.isArray(v) ? [...new Set(v)] : v);
  f.flip = (v) => (Array.isArray(v) ? [...v].reverse() : v);
  f.keys = (v) => (isObject(v) ? Object.keys(v) : v);
  f.values = (v) => (isObject(v) ? Object.values(v) : v);
  f.pick = (v, key) => {
    const has = (x) => isObject(x) && Object.prototype.hasOwnProperty.call(x, key);
    if (Array.isArray(v)) return v.filter(has).map((x) => x[key]);
    return isObject(v) ? (has(v) ? v[key] : undefined) : v;
  };
  f.sum = (v) => (Array.isArray(v) ? num(v).reduce((a, b) => a + b, 0) : v);
  f.min = (v) => (Array.isArray(v) ? (num(v).length ? Math.min(...num(v)) : undefined) : v);
  f.max = (v) => (Array.isArray(v) ? (num(v).length ? Math.max(...num(v)) : undefined) : v);
  f.get = (v, path) => {
    if (path === undefined || v === null || typeof v !== 'object') return v;
    let cur = v;
    for (const part of path.split('.')) {
      if (cur === null || typeof cur !== 'object' || !Object.prototype.hasOwnProperty.call(cur, part)) return undefined;
      cur = cur[part];
    }
    return cur;
  };
};

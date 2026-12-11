'use strict';

// Mustache.compile(template): a memoised render function for one template (at most 100 kept, least recently used dropped)
module.exports = function (Mustache) {
  const LIMIT = 100;
  const memo = new Map();
  const touch = (template) => {
    const fn = memo.get(template);
    memo.delete(template);
    memo.set(template, fn);
  };
  Mustache.compile = function compile(template) {
    if (memo.has(template)) {
      touch(template);
      return memo.get(template);
    }
    const fn = (view, partials) => {
      if (memo.get(template) === fn) touch(template);
      return Mustache.render(template, view, partials);
    };
    memo.set(template, fn);
    if (memo.size > LIMIT) memo.delete(memo.keys().next().value);
    return fn;
  };
  Mustache.compile.size = () => memo.size;
  Mustache.compile.clear = () => memo.clear();
};

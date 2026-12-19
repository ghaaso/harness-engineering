'use strict';
const { words, cap } = require('./_words.js');

// word-based and first-letter case filters, and Mustache.words(text)
module.exports = function (Mustache) {
  const f = Mustache.registry.filters;
  const swap = (c) => (c === c.toUpperCase() ? c.toLowerCase() : c.toUpperCase());
  Mustache.words = (text) => words(text);
  f.title = (v) => String(v).split(/(\s+)/).map((w) => (/^\s*$/.test(w) ? w : cap(w))).join('');
  f.camel = (v, mode) => words(v).map((w, i) => (i === 0 && mode !== 'upper' ? w.toLowerCase() : cap(w))).join('');
  f.snake = (v) => words(v).map((w) => w.toLowerCase()).join('_');
  f.kebab = (v) => words(v).map((w) => w.toLowerCase()).join('-');
  f.constant = (v) => words(v).map((w) => w.toUpperCase()).join('_');
  f.swap = (v) => Array.from(String(v), swap).join('');
  f.initials = (v) => words(v).map((w) => w.charAt(0).toUpperCase()).join('');
  f.ucfirst = (v) => String(v).charAt(0).toUpperCase() + String(v).slice(1);
  f.lcfirst = (v) => String(v).charAt(0).toLowerCase() + String(v).slice(1);
  f.words = (v) => words(v).join(' ');

  // the style of a text: snake, kebab, constant, camel, pascal, title, upper, lower, mixed, or none when it has no ASCII letter
  const STYLES = [['snake', /^[a-z0-9]+(_[a-z0-9]+)+$/], ['kebab', /^[a-z0-9]+(-[a-z0-9]+)+$/], ['constant', /^[A-Z0-9]+(_[A-Z0-9]+)+$/],
    ['camel', /^[a-z][a-z0-9]*([A-Z][a-z0-9]+)+$/], ['pascal', /^([A-Z][a-z0-9]+){2,}$/], ['title', /^[A-Z][a-z0-9]*( [A-Z][a-z0-9]*)+$/]];
  Mustache.caseOf = (text) => {
    const s = String(text);
    if (!/[A-Za-z]/.test(s)) return 'none';
    const hit = STYLES.find(([, re]) => re.test(s));
    if (hit) return hit[0];
    return !/[a-z]/.test(s) ? 'upper' : !/[A-Z]/.test(s) ? 'lower' : 'mixed';
  };
  f.caseof = (v) => Mustache.caseOf(v);
};

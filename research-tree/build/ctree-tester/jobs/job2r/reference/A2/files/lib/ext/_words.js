'use strict';

// the words of a text: runs of ASCII letters (split between a lower-case and a following upper-case letter, and
// between an upper-case run and a capitalised word) and runs of digits; everything else separates
const WORD = /[A-Z]+(?![a-z])|[A-Z]?[a-z]+|[0-9]+/g;
const words = (v) => String(v).match(WORD) || [];
const cap = (w) => w.charAt(0).toUpperCase() + w.slice(1).toLowerCase();

module.exports = { words, cap };

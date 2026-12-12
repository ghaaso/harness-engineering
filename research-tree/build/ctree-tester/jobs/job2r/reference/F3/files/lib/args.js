'use strict';
const { MustacheError } = require('./errors.js');

// split a tag's text at the "|" signs that are not inside double quotes
function splitPipes(text) {
  const parts = [];
  let cur = '';
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (quoted && ch === '\\') { cur += ch + (text[++i] || ''); continue; }
    if (ch === '"') quoted = !quoted;
    if (ch === '|' && !quoted) { parts.push(cur); cur = ''; continue; }
    cur += ch;
  }
  parts.push(cur);
  return parts;
}

// the words of one filter part; a word may hold double-quoted text with spaces, \" and \\
function words(part) {
  const out = [];
  let i = 0;
  while (i < part.length) {
    if (/\s/.test(part[i])) { i++; continue; }
    let word = '';
    while (i < part.length && !/\s/.test(part[i])) {
      if (part[i] !== '"') { word += part[i++]; continue; }
      i++;
      while (i < part.length && part[i] !== '"') {
        if (part[i] === '\\' && i + 1 < part.length) i++;
        word += part[i++];
      }
      if (part[i] !== '"') throw new MustacheError('UNTERMINATED_QUOTE', 'unterminated quote in filter arguments');
      i++;
    }
    out.push(word);
  }
  return out;
}

module.exports = { splitPipes, words };

'use strict';
const { MustacheError } = require('../errors.js');

const KEYS = ['standalone', 'nested', 'marker', 'strict'];

// the validated options of config.comments, with their defaults
function options(raw) {
  if (raw === undefined) raw = {};
  if (raw === null || typeof raw !== 'object' || Array.isArray(raw)) throw new MustacheError('INVALID_OPTION', 'comments must be an object');
  for (const key of Object.keys(raw)) {
    if (!KEYS.includes(key)) throw new MustacheError('INVALID_OPTION', 'unknown comments option "' + key + '"');
    if (key !== 'marker' && typeof raw[key] !== 'boolean') throw new MustacheError('INVALID_OPTION', 'comments option "' + key + '" must be true or false');
  }
  const marker = raw.marker === undefined ? '--' : raw.marker;
  if (typeof marker !== 'string' || !/^[-=#*~_+]+$/.test(marker)) throw new MustacheError('INVALID_OPTION', 'invalid comment marker');
  return { standalone: raw.standalone === true, nested: raw.nested === true, strict: raw.strict === true, marker };
}

const lineOf = (text, at) => text.slice(0, at).split('\n').length;

// every block comment of the template: { start, end, text, line }; an unterminated opening stays text (or is an error when strict)
function find(template, tags, opts) {
  const open = tags[0] + '!' + opts.marker;
  const close = opts.marker + tags[1];
  const found = [];
  let at = 0;
  while ((at = template.indexOf(open, at)) >= 0) {
    let depth = 1;
    let scan = at + open.length;
    let end = -1;
    while (depth > 0) {
      const c = template.indexOf(close, scan);
      const o = opts.nested ? template.indexOf(open, scan) : -1;
      if (c < 0) break;
      if (o >= 0 && o < c) { depth += 1; scan = o + open.length; continue; }
      depth -= 1;
      scan = c + close.length;
      if (depth === 0) end = scan;
    }
    if (end < 0) {
      if (opts.strict) throw new MustacheError('UNCLOSED_COMMENT', 'unclosed block comment at line ' + lineOf(template, at));
      at += open.length;
      continue;
    }
    found.push({ start: at, end, text: template.slice(at + open.length, end - close.length), line: lineOf(template, at) });
    at = end;
  }
  return found;
}

// the template without its block comments (whole lines when a comment stands alone and options.standalone is set)
function strip(template, tags, opts) {
  let out = '';
  let from = 0;
  for (const c of find(template, tags, opts)) {
    let start = c.start;
    let end = c.end;
    if (opts.standalone) {
      const ls = template.lastIndexOf('\n', start - 1) + 1;
      const nl = template.indexOf('\n', end);
      const stop = nl < 0 ? template.length : nl;
      if (/^[ \t]*$/.test(template.slice(ls, start)) && /^[ \t]*$/.test(template.slice(end, stop))) { start = ls; end = nl < 0 ? stop : stop + 1; }
    }
    if (start < from) continue;
    out += template.slice(from, start);
    from = end;
  }
  return out + template.slice(from);
}

module.exports = { options, find, strip };

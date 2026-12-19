'use strict';
const { MustacheError } = require('../errors.js');

const KEYS = ['space', 'keep', 'strict'];
const KEEP = /^[!#$&'()*+,/:;=?@[\]]$/;

// the validated options of config.urlOptions, with their defaults
function options(raw) {
  if (raw === undefined) raw = {};
  if (raw === null || typeof raw !== 'object' || Array.isArray(raw)) throw new MustacheError('INVALID_OPTION', 'urlOptions must be an object');
  for (const key of Object.keys(raw)) if (!KEYS.includes(key)) throw new MustacheError('INVALID_OPTION', 'unknown url option "' + key + '"');
  if (raw.space !== undefined && raw.space !== 'percent' && raw.space !== 'plus') throw new MustacheError('INVALID_OPTION', 'url option "space" must be "percent" or "plus"');
  if (raw.keep !== undefined && typeof raw.keep !== 'string') throw new MustacheError('INVALID_OPTION', 'url option "keep" must be a string');
  const keep = Array.from(raw.keep || '');
  for (const ch of keep) if (!KEEP.test(ch)) throw new MustacheError('INVALID_OPTION', 'invalid url keep character "' + ch + '"');
  if (raw.strict !== undefined && typeof raw.strict !== 'boolean') throw new MustacheError('INVALID_OPTION', 'url option "strict" must be true or false');
  return { space: raw.space || 'percent', keep, strict: raw.strict === true };
}

// percent-encoding as encodeURIComponent does it; lone surrogates become U+FFFD first
function encode(value, opts) {
  const base = (s) => {
    let out = encodeURIComponent(s);
    if (opts.strict) out = out.replace(/[!'()*]/g, (c) => '%' + c.charCodeAt(0).toString(16).toUpperCase());
    return out;
  };
  let out = base(String(value).toWellFormed());
  for (const ch of new Set(opts.keep)) out = out.split(base(ch)).join(ch);
  return opts.space === 'plus' ? out.split('%20').join('+') : out;
}

// the reverse; text that is not valid percent-encoding is returned as it is
function decode(text, plus) {
  const s = String(text);
  try {
    return decodeURIComponent(plus ? s.replace(/\+/g, ' ') : s);
  } catch (e) {
    return s;
  }
}

module.exports = { options, encode, decode };

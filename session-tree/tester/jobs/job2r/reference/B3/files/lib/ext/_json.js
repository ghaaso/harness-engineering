'use strict';
const { MustacheError } = require('../errors.js');

const KEYS = ['ascii', 'slash', 'html', 'controls', 'maxLength'];
const hex = (c) => '\\u' + c.charCodeAt(0).toString(16).padStart(4, '0');

// the validated options of config.jsonOptions, all four default to false
function options(raw) {
  if (raw === undefined) raw = {};
  if (raw === null || typeof raw !== 'object' || Array.isArray(raw)) throw new MustacheError('INVALID_OPTION', 'jsonOptions must be an object');
  for (const key of Object.keys(raw)) if (!KEYS.includes(key)) throw new MustacheError('INVALID_OPTION', 'unknown json option "' + key + '"');
  for (const key of KEYS.slice(0, 4)) {
    if (raw[key] !== undefined && typeof raw[key] !== 'boolean') throw new MustacheError('INVALID_OPTION', 'json option "' + key + '" must be true or false');
  }
  if (raw.maxLength !== undefined && !(Number.isInteger(raw.maxLength) && raw.maxLength >= 1)) throw new MustacheError('INVALID_OPTION', 'json option "maxLength" must be a whole number of at least 1');
  return { maxLength: raw.maxLength, ascii: raw.ascii === true, slash: raw.slash === true, html: raw.html === true, controls: raw.controls === true };
}

// the inside of a JSON string literal for the string form of the value
function escape(value, opts) {
  let text = String(value);
  if (opts.maxLength && Array.from(text).length > opts.maxLength) text = Array.from(text).slice(0, opts.maxLength).join('') + '…';
  let out = JSON.stringify(text).slice(1, -1);
  if (opts.controls) out = out.replace(/[\u007f-\u009f]/g, hex);
  if (opts.ascii) out = out.replace(/[\u0080-\uffff]/g, hex);
  if (opts.slash) out = out.replace(/\//g, '\\/');
  if (opts.html) out = out.replace(/[<>&\u2028\u2029]/g, hex);
  return out;
}

function unescape(text) {
  try {
    return JSON.parse('"' + text + '"');
  } catch (e) {
    throw new MustacheError('INVALID_JSON_STRING', 'invalid JSON string text');
  }
}

module.exports = { options, escape, unescape };

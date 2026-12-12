'use strict';
const { MustacheError } = require('../errors.js');

const KEYS = ['style', 'safe'];
const STYLES = ['single', 'double', 'ansi'];
const SAFE = /^[A-Za-z0-9_@%+=:,./-]+$/;

// the validated options of config.shellOptions, with the defaults filled in
function options(raw) {
  if (raw === undefined) raw = {};
  if (raw === null || typeof raw !== 'object' || Array.isArray(raw)) throw new MustacheError('INVALID_OPTION', 'shellOptions must be an object');
  for (const key of Object.keys(raw)) if (!KEYS.includes(key)) throw new MustacheError('INVALID_OPTION', 'unknown shell option "' + key + '"');
  if (raw.style !== undefined && !STYLES.includes(raw.style)) throw new MustacheError('INVALID_OPTION', 'shell option "style" must be "single", "double" or "ansi"');
  if (raw.safe !== undefined && typeof raw.safe !== 'boolean') throw new MustacheError('INVALID_OPTION', 'shell option "safe" must be true or false');
  return { style: raw.style || 'single', safe: raw.safe === true };
}

const hex = (c) => '\\x' + c.charCodeAt(0).toString(16).padStart(2, '0');
const NAMED = { '\\': '\\\\', "'": "\\'", '\n': '\\n', '\r': '\\r', '\t': '\\t' };

// one shell word for the string form of the value
function quote(value, opts) {
  const s = String(value);
  if (s.includes('\0')) throw new MustacheError('INVALID_VALUE', 'a shell word cannot contain a NUL character');
  if (opts.safe && SAFE.test(s)) return s;
  if (opts.style === 'double') return '"' + s.replace(/[\\"$`]/g, '\\$&') + '"';
  if (opts.style === 'ansi') return "$'" + s.replace(/[\\'\n\r\t\u0000-\u001f\u007f]/g, (c) => NAMED[c] || hex(c)) + "'";
  return "'" + s.replace(/'/g, "'\\''") + "'";
}

module.exports = { options, quote };

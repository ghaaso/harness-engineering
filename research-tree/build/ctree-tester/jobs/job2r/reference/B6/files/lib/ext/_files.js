'use strict';
const fs = require('node:fs');
const { MustacheError } = require('../errors.js');

const KEYS = ['config', 'partialsDir', 'partials', 'partialsExt', 'partialsNested', 'encoding', 'eol', 'maxBytes', 'cache'];
const ENCODINGS = { utf8: 'utf8', 'utf-8': 'utf8', latin1: 'latin1', ascii: 'ascii' };
const SEGMENT = /^[\w-][\w.-]*$/;
const bad = (message) => new MustacheError('INVALID_OPTION', message);

// the validated options of renderFile, with the defaults filled in
function options(raw) {
  if (raw === undefined) raw = {};
  if (raw === null || typeof raw !== 'object' || Array.isArray(raw)) throw bad('renderFile options must be an object');
  for (const key of Object.keys(raw)) if (!KEYS.includes(key)) throw bad('unknown renderFile option "' + key + '"');
  const encoding = raw.encoding === undefined ? 'utf8' : ENCODINGS[raw.encoding];
  if (!encoding) throw bad('unsupported encoding "' + raw.encoding + '"');
  if (raw.partialsExt !== undefined && !(typeof raw.partialsExt === 'string' && /^\.[\w-]+$/.test(raw.partialsExt))) throw bad('invalid partialsExt');
  if (raw.eol !== undefined && raw.eol !== 'keep' && raw.eol !== 'lf') throw bad('eol must be "keep" or "lf"');
  if (raw.maxBytes !== undefined && !(Number.isInteger(raw.maxBytes) && raw.maxBytes >= 1)) throw bad('maxBytes must be a whole number of at least 1');
  return { ...raw, encoding, partialsExt: raw.partialsExt || '.mustache', eol: raw.eol || 'keep' };
}

// a partial name made of segments of letters, digits, _, - and ., none starting with a dot; "/" only when nested names are allowed
const validName = (name, nested) => (nested ? name.split('/') : [name]).every((s) => SEGMENT.test(s));

const cache = new Map();
const counts = { reads: 0, hits: 0 };

// the text of a file; throws MustacheError for a directory or a file over maxBytes, returns null when it cannot be read
function readText(file, opts) {
  let st;
  try {
    st = fs.statSync(file);
  } catch (e) {
    return null;
  }
  if (!st.isFile()) throw new MustacheError('NOT_A_FILE', 'not a file: "' + file + '"');
  if (opts.maxBytes && st.size > opts.maxBytes) throw new MustacheError('FILE_TOO_LARGE', 'file too large: "' + file + '"');
  const hit = opts.cache === true && cache.get(file);
  if (hit && hit.mtimeMs === st.mtimeMs && hit.size === st.size && hit.key === opts.encoding + opts.eol) {
    counts.hits += 1;
    return hit.text;
  }
  let text;
  try {
    text = fs.readFileSync(file).toString(opts.encoding);
  } catch (e) {
    return null;
  }
  counts.reads += 1;
  if (opts.encoding === 'utf8' && text.charCodeAt(0) === 0xfeff) text = text.slice(1);
  if (opts.eol === 'lf') text = text.replace(/\r\n/g, '\n');
  if (opts.cache === true) cache.set(file, { mtimeMs: st.mtimeMs, size: st.size, key: opts.encoding + opts.eol, text });
  return text;
}

const stats = () => ({ reads: counts.reads, hits: counts.hits, size: cache.size });
const clear = () => { cache.clear(); counts.reads = 0; counts.hits = 0; };

module.exports = { options, validName, readText, stats, clear };

'use strict';
const { MustacheError } = require('../errors.js');

const TYPES = {
  string: (v) => typeof v === 'string',
  number: (v) => typeof v === 'number',
  boolean: (v) => typeof v === 'boolean',
  array: Array.isArray,
  object: (v) => v !== null && typeof v === 'object' && !Array.isArray(v),
};
const KEYS = ['name', 'type', 'optional', 'oneOf'];
const bad = (message) => new MustacheError('INVALID_OPTION', message);
const isObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);

// the validated entries of config.required, each as { name, type, optional, oneOf }
function entries(raw) {
  if (raw === undefined) return [];
  if (!Array.isArray(raw)) throw bad('required must be an array of names');
  return raw.map((entry) => {
    if (typeof entry === 'string') return { name: entry };
    if (!isObject(entry)) throw bad('required must be an array of names');
    for (const key of Object.keys(entry)) if (!KEYS.includes(key)) throw bad('unknown required entry key "' + key + '"');
    if (entry.oneOf !== undefined) {
      if (!(Array.isArray(entry.oneOf) && entry.oneOf.length >= 2 && entry.oneOf.every((n) => typeof n === 'string'))) throw bad('oneOf needs at least two names');
      if (Object.keys(entry).length > 1) throw bad('oneOf cannot be combined with other keys');
      return { oneOf: entry.oneOf };
    }
    if (typeof entry.name !== 'string' || entry.name === '') throw bad('required entry needs a name');
    if (entry.type !== undefined && !Object.prototype.hasOwnProperty.call(TYPES, entry.type)) throw bad('invalid type "' + entry.type + '" for required variable "' + entry.name + '"');
    if (entry.optional !== undefined && typeof entry.optional !== 'boolean') throw bad('required entry "optional" must be true or false');
    return { name: entry.name, type: entry.type, optional: entry.optional === true };
  });
}

// the checks of one render: the entries, with the names of the template added when asked for; returns the problems found
function check(list, lookup) {
  const problems = [];
  const add = (code, name, message) => problems.push({ code, name, message });
  for (const e of list) {
    if (e.oneOf) {
      if (e.oneOf.every((n) => lookup(n) === undefined)) add('MISSING_ONE_OF', e.oneOf.join(','), 'one of ' + e.oneOf.map((n) => '"' + n + '"').join(', ') + ' is required');
      continue;
    }
    const value = lookup(e.name);
    if (value === undefined) {
      if (!e.optional) add('MISSING_VARIABLE', e.name, 'missing required variable "' + e.name + '"');
    } else if (e.type && !TYPES[e.type](value)) {
      add('WRONG_TYPE', e.name, 'required variable "' + e.name + '" must be ' + (e.type === 'array' || e.type === 'object' ? 'an ' : 'a ') + e.type);
    }
  }
  return problems;
}

module.exports = { entries, check };

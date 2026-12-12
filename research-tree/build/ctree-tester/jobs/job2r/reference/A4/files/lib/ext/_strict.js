'use strict';
const { MustacheError } = require('../errors.js');

const KEYS = ['variables', 'sections', 'partials', 'ignore'];

// the validated form of config.strict, or null when strict mode is off
function options(raw) {
  if (raw === undefined || raw === false) return null;
  if (raw === true) return { variables: true, sections: false, partials: false, ignore: [] };
  if (raw === null || typeof raw !== 'object' || Array.isArray(raw)) throw new MustacheError('INVALID_OPTION', 'strict must be true, false or an object');
  for (const key of Object.keys(raw)) if (!KEYS.includes(key)) throw new MustacheError('INVALID_OPTION', 'unknown strict option "' + key + '"');
  for (const key of ['variables', 'sections', 'partials']) {
    if (raw[key] !== undefined && typeof raw[key] !== 'boolean') throw new MustacheError('INVALID_OPTION', 'strict option "' + key + '" must be true or false');
  }
  if (raw.ignore !== undefined && !(Array.isArray(raw.ignore) && raw.ignore.every((n) => typeof n === 'string'))) {
    throw new MustacheError('INVALID_OPTION', 'strict option "ignore" must be an array of names');
  }
  return { variables: raw.variables !== false, sections: raw.sections === true, partials: raw.partials === true, ignore: raw.ignore || [] };
}

// a name is ignored when it is listed, or when it starts with the text before ".*" of a listed pattern
const ignored = (opts, name) => opts.ignore.some((p) => (p.endsWith('.*') ? name.startsWith(p.slice(0, -1)) : p === name));

module.exports = { options, ignored };

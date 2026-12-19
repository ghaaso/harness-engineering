'use strict';
const { MustacheError } = require('../errors.js');

const KEYS = ['sections', 'partials', 'total', 'inverted'];
const whole = (n) => Number.isInteger(n) && n >= 1;

// the validated form of config.maxDepth, or null when there is no limit
function options(raw) {
  if (raw === undefined) return null;
  if (whole(raw)) return { total: raw, inverted: false };
  if (raw === null || typeof raw !== 'object' || Array.isArray(raw)) throw new MustacheError('INVALID_OPTION', 'maxDepth must be a whole number of at least 1');
  for (const key of Object.keys(raw)) if (!KEYS.includes(key)) throw new MustacheError('INVALID_OPTION', 'unknown maxDepth option "' + key + '"');
  for (const key of ['sections', 'partials', 'total']) {
    if (raw[key] !== undefined && !whole(raw[key])) throw new MustacheError('INVALID_OPTION', 'maxDepth option "' + key + '" must be a whole number of at least 1');
  }
  if (raw.inverted !== undefined && typeof raw.inverted !== 'boolean') throw new MustacheError('INVALID_OPTION', 'maxDepth option "inverted" must be true or false');
  return { sections: raw.sections, partials: raw.partials, total: raw.total, inverted: raw.inverted === true };
}

// config.maxDepth: a number, or { sections, partials, total, inverted }; sections and partials may nest at most this deep
module.exports = function (Mustache) {
  const open = { sections: 0, partials: 0 };
  const current = () => {
    const cur = Mustache.registry.current;
    return cur && !Array.isArray(cur) ? options(cur.maxDepth) : null;
  };
  Mustache.registry.hooks.beforeRender.push((ctx) => {
    const c = ctx.config;
    if (c && !Array.isArray(c) && typeof c === 'object') options(c.maxDepth);
  });

  function exceeded(kind, limit, token, depth) {
    const message = kind === 'total' ? 'nesting deeper than ' + limit : kind + ' nested deeper than ' + limit;
    return Object.assign(new MustacheError('DEPTH_EXCEEDED', message), { kind: token[0] === '>' ? 'partial' : 'section', tag: token[1], limit, depth });
  }
  function wrap(method, kind, counts) {
    const original = Mustache.Writer.prototype[method];
    Mustache.Writer.prototype[method] = function (token, ...rest) {
      const opts = current();
      if (!opts || (kind === 'sections' && method === 'renderInverted' && !opts.inverted)) return original.call(this, token, ...rest);
      open[kind] += 1;
      try {
        const total = open.sections + open.partials;
        if (opts.total && total > opts.total) throw exceeded('total', opts.total, token, total);
        if (opts[kind] && open[kind] > opts[kind]) throw exceeded(kind, opts[kind], token, open[kind]);
        return original.call(this, token, ...rest);
      } finally {
        open[kind] -= 1;
      }
    };
  }
  wrap('renderSection', 'sections');
  wrap('renderInverted', 'sections');
  wrap('renderPartial', 'partials');

  // the deepest nesting of section tags (both kinds) and partial tags in a template; a partial tag counts as one level and is not followed
  const deepest = (tokens) => Math.max(0, ...tokens.map((t) => (t[0] === '#' || t[0] === '^' ? 1 + deepest(t[4]) : t[0] === '>' ? 1 : 0)));
  Mustache.depthOf = (template, tags) => deepest(Mustache.parse(template, tags));
};

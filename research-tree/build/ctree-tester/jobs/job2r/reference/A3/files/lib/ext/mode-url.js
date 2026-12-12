'use strict';
const { options, encode, decode } = require('./_url.js');

// config.mode 'url': {{x}} is percent-encoded; config.urlOptions { space, keep, strict }; filters urlencode, urldecode, qs
module.exports = function (Mustache) {
  const current = () => (Mustache.registry.current || {}).urlOptions;
  Mustache.registry.escapers.url = (v) => encode(v, options(current()));
  Mustache.registry.hooks.beforeRender.push((ctx) => {
    const c = ctx.config;
    if (c && typeof c === 'object' && !Array.isArray(c) && c.mode === 'url') options(c.urlOptions);
  });
  // a query string read into an object: a key given twice gives an array, a key without = gives an empty string
  const parseQuery = (query, plus) => {
    const out = Object.create(null);
    for (const part of String(query).replace(/^[?]/, '').split('&')) {
      if (part === '') continue;
      const eq = part.indexOf('=');
      const key = decode(eq < 0 ? part : part.slice(0, eq), plus);
      const value = eq < 0 ? '' : decode(part.slice(eq + 1), plus);
      out[key] = key in out ? [].concat(out[key], value) : value;
    }
    return out;
  };
  Mustache.url = {
    encode: (value, opts) => encode(value, options(opts)),
    decode: (text, opts) => decode(text, opts && opts.space === 'plus'),
    parse: (query, opts) => parseQuery(query, options(opts).space === 'plus'),
  };
  const f = Mustache.registry.filters;
  f.urlencode = (v, ...flags) => encode(v, options({ space: flags.includes('plus') ? 'plus' : 'percent', strict: flags.includes('strict') }));
  f.urldecode = (v, flag) => decode(v, flag === 'plus');
  f.qsparse = (v, flag) => parseQuery(v, flag === 'plus');
  f.qs = (v) => {
    if (v === null || typeof v !== 'object' || Array.isArray(v)) return v;
    const plain = options({});
    const pairs = [];
    for (const [key, value] of Object.entries(v)) {
      for (const item of Array.isArray(value) ? value : [value]) if (item != null) pairs.push(encode(key, plain) + '=' + encode(item, plain));
    }
    return pairs.join('&');
  };
};

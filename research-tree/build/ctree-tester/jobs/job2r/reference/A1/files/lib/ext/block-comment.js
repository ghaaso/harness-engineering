'use strict';
const { options, find, strip } = require('./_comments.js');

// {{!-- ... --}}: a comment that may span lines and contain "}}"
module.exports = function (Mustache) {
  const tagsOf = (config) => {
    const t = Array.isArray(config) ? config : config && typeof config === 'object' ? config.tags : undefined;
    return Array.isArray(t) && t.length === 2 && t.every((x) => typeof x === 'string') ? t : Mustache.tags;
  };
  const optsOf = (config) => options(config && typeof config === 'object' && !Array.isArray(config) ? config.comments : undefined);

  Mustache.stripBlockComments = (template, tags, opts) => strip(String(template), tags || Mustache.tags, options(opts));
  Mustache.blockComments = (template, tags, opts) => find(String(template), tags || Mustache.tags, options(opts)).map(({ text, line, start, end }) => ({ text, line, start, end }));

  Mustache.registry.hooks.beforeRender.push((ctx) => {
    const tags = tagsOf(ctx.config);
    const opts = optsOf(ctx.config);
    ctx.template = strip(ctx.template, tags, opts);
    const p = ctx.partials;
    const clean = (v) => (typeof v === 'string' ? strip(v, tags, opts) : v);
    if (typeof p === 'function') ctx.partials = (name) => clean(p(name));
    else if (p && typeof p === 'object') ctx.partials = Object.fromEntries(Object.entries(p).map(([k, v]) => [k, clean(v)]));
  });
};

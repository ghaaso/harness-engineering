'use strict';

// {{name ?? fallback}}: the value when it is truthy, else the fallback text as it is written
module.exports = function (Mustache) {
  Mustache.registry.hooks.beforeRender.push((ctx) => {
    ctx.template = ctx.template.replace(/\{\{\s*([\w.]+)\s*\?\?\s*([^{}]*?)\s*\}\}/g,
      (_, name, fallback) => '{{#' + name + '}}{{' + name + '}}{{/' + name + '}}{{^' + name + '}}' + fallback + '{{/' + name + '}}');
  });
};

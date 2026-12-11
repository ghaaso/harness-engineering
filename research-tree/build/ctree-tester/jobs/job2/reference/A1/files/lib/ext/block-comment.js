'use strict';

// {{!-- ... --}}: a comment that may span lines and contain "}}"
module.exports = function (Mustache) {
  Mustache.registry.hooks.beforeRender.push((ctx) => {
    ctx.template = ctx.template.replace(/\{\{!--[\s\S]*?--\}\}/g, '');
  });
};

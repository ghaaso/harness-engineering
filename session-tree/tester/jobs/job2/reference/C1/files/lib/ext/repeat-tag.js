'use strict';

// {{#repeat N}} ... {{/repeat}}: the body N times (N a whole number written in the template)
module.exports = function (Mustache) {
  Mustache.registry.hooks.beforeRender.push((ctx) => {
    ctx.template = ctx.template.replace(/\{\{#repeat\s+(\d+)\s*\}\}([\s\S]*?)\{\{\/repeat\s*\}\}/g,
      (_, n, body) => body.repeat(Number(n)));
  });
};

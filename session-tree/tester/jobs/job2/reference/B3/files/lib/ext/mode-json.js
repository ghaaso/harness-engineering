'use strict';

// config.mode 'json': {{x}} is safe inside a JSON string literal
module.exports = function (Mustache) {
  Mustache.registry.escapers.json = (v) => JSON.stringify(String(v)).slice(1, -1);
};

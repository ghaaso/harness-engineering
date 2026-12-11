'use strict';

// config.mode 'shell': {{x}} becomes one single-quoted shell word
module.exports = function (Mustache) {
  Mustache.registry.escapers.shell = (v) => "'" + String(v).replace(/'/g, "'\\''") + "'";
};

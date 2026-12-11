'use strict';

// config.mode 'url': {{x}} is percent-encoded
module.exports = function (Mustache) {
  Mustache.registry.escapers.url = (v) => encodeURIComponent(String(v));
};

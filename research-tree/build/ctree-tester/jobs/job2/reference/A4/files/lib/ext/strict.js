'use strict';
const { MustacheError } = require('../errors.js');

// config.strict: a variable tag whose value is undefined is an error
module.exports = function (Mustache) {
  for (const method of ['escapedValue', 'unescapedValue']) {
    const original = Mustache.Writer.prototype[method];
    Mustache.Writer.prototype[method] = function (token, context, config) {
      const cur = Mustache.registry.current;
      if (cur && cur.strict && context.lookup(token[1]) === undefined) {
        throw new MustacheError('UNDEFINED_VARIABLE', 'undefined variable "' + token[1] + '"');
      }
      return original.call(this, token, context, config);
    };
  }
};

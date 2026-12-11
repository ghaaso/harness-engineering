'use strict';

class MustacheError extends Error {
  constructor(code, detail) {
    super('mustache: ' + detail);
    this.name = 'MustacheError';
    this.code = code;
  }
}

module.exports = { MustacheError };

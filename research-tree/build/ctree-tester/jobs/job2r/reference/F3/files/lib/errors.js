'use strict';

const CODE = /^[A-Z][A-Z0-9]*(_[A-Z0-9]+)*$/;

// new MustacheError(code, detail[, { cause, line, column }])
class MustacheError extends Error {
  constructor(code, detail, options) {
    if (typeof code !== 'string' || !CODE.test(code)) throw new MustacheError('INVALID_ERROR_CODE', 'invalid error code "' + String(code) + '"');
    const opts = options || {};
    super('mustache: ' + detail, opts.cause === undefined ? undefined : { cause: opts.cause });
    this.name = 'MustacheError';
    this.code = code;
    if (opts.line !== undefined) this.line = opts.line;
    if (opts.column !== undefined) this.column = opts.column;
  }

  toString() {
    return 'MustacheError [' + this.code + ']: ' + this.message;
  }

  toJSON() {
    const out = { name: this.name, code: this.code, message: this.message };
    if (this.line !== undefined) { out.line = this.line; out.column = this.column; }
    return out;
  }

  static is(value) {
    return value instanceof MustacheError;
  }
}

module.exports = { MustacheError };

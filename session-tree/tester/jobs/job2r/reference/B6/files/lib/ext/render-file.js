'use strict';
const path = require('node:path');
const fs = require('node:fs');
const { MustacheError } = require('../errors.js');
const files = require('./_files.js');

// Mustache.renderFile(path, view, options), Mustache.renderFileAsync(...), Mustache.renderFile.stats() and .clear()
module.exports = function (Mustache) {
  function partialsOf(opts) {
    if (!opts.partialsDir && !opts.partials) return undefined;
    return (name) => {
      if (opts.partials && Object.prototype.hasOwnProperty.call(opts.partials, name)) return opts.partials[name];
      if (!opts.partialsDir || !files.validName(name, opts.partialsNested === true)) return '';
      const text = files.readText(path.join(opts.partialsDir, name + opts.partialsExt), opts);
      return text === null ? '' : text;
    };
  }
  function load(file, opts) {
    const text = files.readText(file, opts);
    if (text === null) throw new MustacheError('FILE_NOT_FOUND', 'file not found: "' + file + '"');
    return text;
  }

  Mustache.renderFile = function renderFile(file, view, options) {
    const opts = files.options(options);
    const template = load(file, opts);
    return Mustache.render(template, view, partialsOf(opts), opts.config);
  };
  Mustache.renderFileAsync = async function renderFileAsync(file, view, options) {
    const opts = files.options(options);
    await fs.promises.access(file).catch(() => { throw new MustacheError('FILE_NOT_FOUND', 'file not found: "' + file + '"'); });
    return Mustache.render(load(file, opts), view, partialsOf(opts), opts.config);
  };
  Mustache.renderFile.stats = files.stats;
  Mustache.renderFile.clear = files.clear;
};

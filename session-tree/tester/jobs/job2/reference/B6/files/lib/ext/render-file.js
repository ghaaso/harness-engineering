'use strict';
const fs = require('node:fs');
const path = require('node:path');
const { MustacheError } = require('../errors.js');

// Mustache.renderFile(path, view, { partialsDir, config })
module.exports = function (Mustache) {
  Mustache.renderFile = function renderFile(file, view, options = {}) {
    let template;
    try {
      template = fs.readFileSync(file, 'utf8');
    } catch (e) {
      throw new MustacheError('FILE_NOT_FOUND', 'file not found: "' + file + '"');
    }
    let partials;
    if (options.partialsDir) {
      partials = (name) => {
        if (!/^[\w.-]+$/.test(name) || name.startsWith('.')) return '';
        try {
          return fs.readFileSync(path.join(options.partialsDir, name + '.mustache'), 'utf8');
        } catch (e) {
          return '';
        }
      };
    }
    return Mustache.render(template, view, partials, options.config);
  };
};

'use strict';
const fs = require('node:fs');
const path = require('node:path');
const Mustache = require('../mustache.js');
require('./core.js');
Mustache.MustacheError = require('./errors.js').MustacheError;

const dir = path.join(__dirname, 'ext');
Mustache.extensions = [];
for (const file of fs.readdirSync(dir).filter((f) => f.endsWith('.js')).sort()) {
  require(path.join(dir, file))(Mustache);
  Mustache.extensions.push(file.slice(0, -3));
}

module.exports = Mustache;

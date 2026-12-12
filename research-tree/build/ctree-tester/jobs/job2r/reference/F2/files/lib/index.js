'use strict';
const fs = require('node:fs');
const path = require('node:path');
const Mustache = require('../mustache.js');
require('./core.js');

const dir = path.join(__dirname, 'ext');
const only = (process.env.MUSTACHE_EXT_ONLY || '').split(',').map((s) => s.trim()).filter(Boolean);
const skip = new Set((process.env.MUSTACHE_EXT_SKIP || '').split(',').map((s) => s.trim()).filter(Boolean));

// an extension is a plain .js file directly in lib/ext/; names starting with _ or . are helpers, not extensions
function isExtension(entry) {
  return entry.isFile() && entry.name.endsWith('.js') && !/^[_.]/.test(entry.name);
}

const names = fs.readdirSync(dir, { withFileTypes: true }).filter(isExtension).map((e) => e.name).sort();
const loaded = [];
const info = new Map();
for (const file of names) {
  const name = file.slice(0, -3);
  if (skip.has(name) || (only.length && !only.includes(name))) continue;
  let init;
  try { init = require(path.join(dir, file)); } catch (e) { throw new Error('mustache: extension "' + name + '" failed: ' + e.message); }
  if (typeof init !== 'function') throw new Error('mustache: extension "' + name + '" must export a function');
  try { init(Mustache); } catch (e) { throw new Error('mustache: extension "' + name + '" failed: ' + e.message); }
  info.set(name, { name, file: path.join(dir, file), index: loaded.length });
  loaded.push(name);
}

Mustache.extensions = Object.freeze(loaded);
Mustache.extensionsDir = dir;
Mustache.hasExtension = (name) => loaded.includes(name);
Mustache.extensionInfo = (name) => (info.has(name) ? { ...info.get(name) } : undefined);

module.exports = Mustache;

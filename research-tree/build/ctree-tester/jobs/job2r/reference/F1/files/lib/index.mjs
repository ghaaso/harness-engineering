import { createRequire } from 'node:module';

const Mustache = createRequire(import.meta.url)('./index.js');

export default Mustache;
export const render = (...args) => Mustache.render(...args);
export const parse = (...args) => Mustache.parse(...args);
export const clearCache = (...args) => Mustache.clearCache(...args);
export const escape = (...args) => Mustache.escape(...args);

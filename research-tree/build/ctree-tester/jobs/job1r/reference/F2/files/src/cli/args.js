import { sortedObject } from '../util.js';

export function parseArgs(argv, { flags = [], options = {}, files = 1 } = {}) {
  const found = [];
  const opts = {};
  let rest = false;
  for (let i = 0; i < argv.length; i += 1) {
    const a = argv[i];
    if (rest || a === '-' || !a.startsWith('-')) {
      found.push(a);
    } else if (a === '--') {
      rest = true;
    } else if (a.startsWith('--')) {
      const eq = a.indexOf('=');
      const name = eq < 0 ? a.slice(2) : a.slice(2, eq);
      if (eq < 0 && flags.includes(name)) {
        opts[name] = true;
      } else if (Object.hasOwn(options, name)) {
        let raw;
        if (eq >= 0) {
          raw = a.slice(eq + 1);
        } else {
          i += 1;
          raw = argv[i];
          if (raw === undefined) return { error: `missing value for --${name}` };
        }
        const v = options[name](raw);
        if (v === undefined) return { error: `bad value for --${name}` };
        opts[name] = v;
      } else {
        return { error: `unknown option --${name}` };
      }
    } else {
      return { error: `unknown option ${a}` };
    }
  }
  if (found.length !== files) return { error: `expected ${files} file${files === 1 ? '' : 's'}` };
  return { files: found, opts: sortedObject(opts) };
}

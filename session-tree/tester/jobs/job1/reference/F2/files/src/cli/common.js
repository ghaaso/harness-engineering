import { parseLog } from '../parse.js';

export function parseArgs(args, { flags = [], options = {} } = {}) {
  const files = [];
  const opts = {};
  for (let i = 0; i < args.length; i += 1) {
    const a = args[i];
    if (a.startsWith('--')) {
      const name = a.slice(2);
      if (flags.includes(name)) {
        opts[name] = true;
      } else if (Object.hasOwn(options, name)) {
        const raw = args[i + 1];
        i += 1;
        if (raw === undefined) return { error: `missing value for --${name}` };
        const v = options[name](raw);
        if (v === undefined) return { error: `bad value for --${name}` };
        opts[name] = v;
      } else {
        return { error: `unknown option --${name}` };
      }
    } else {
      files.push(a);
    }
  }
  if (files.length !== 1) return { error: 'expected exactly one file' };
  return { file: files[0], opts };
}

export function usage(io, name, message) {
  io.err(`evlog ${name}: ${message}\n`);
  return 2;
}

export function loadEvents(io, file, strict) {
  let text;
  try {
    text = io.readText(file);
  } catch {
    return { code: 2, message: `cannot read ${file}` };
  }
  const { events, errors } = parseLog(text);
  for (const e of errors) io.err(`line ${e.line}: ${e.code}\n`);
  if (strict && errors.length > 0) return { code: 3 };
  return { events };
}

export function printJson(io, value) {
  io.out(`${JSON.stringify(value, null, 2)}\n`);
}

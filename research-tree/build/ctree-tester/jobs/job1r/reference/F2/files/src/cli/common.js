import { parseLog } from '../parse.js';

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

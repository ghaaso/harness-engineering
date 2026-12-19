import { formatJson } from './json.js';
import { formatText } from './text.js';
// imports (one line for each form)
export const formats = {
  json: formatJson,
  // entries (one line for each form)
  text: formatText,
};

export function formatNames() {
  return Object.keys(formats).sort();
}

export function formatWith(name, summary) {
  if (!Object.hasOwn(formats, name)) throw new RangeError(`unknown format ${name}`);
  return formats[name](summary);
}

import { compareStr } from '../util.js';
// imports (one line for each validator)
export const validators = {
  // entries (one line for each validator)
};

export function validatorNames() {
  return Object.keys(validators).sort();
}

export function runValidators(events, names = validatorNames()) {
  if (!Array.isArray(names)) throw new TypeError('names must be an array');
  for (const n of names) if (!Object.hasOwn(validators, n)) throw new RangeError(`unknown validator ${n}`);
  const problems = names.flatMap((n) => validators[n](events));
  return problems.sort((a, b) => a.line - b.line || compareStr(a.code, b.code) || compareStr(a.id, b.id));
}

import { compareStr } from '../util.js';

function sortDeep(v) {
  if (Array.isArray(v)) return v.map(sortDeep);
  if (v !== null && typeof v === 'object') return Object.fromEntries(Object.keys(v).sort(compareStr).map((k) => [k, sortDeep(v[k])]));
  return v;
}

export function formatJson(value) {
  return `${JSON.stringify(sortDeep(value), null, 2)}\n`;
}

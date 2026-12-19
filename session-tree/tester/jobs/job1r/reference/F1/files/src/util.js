export function compareStr(a, b) {
  return a < b ? -1 : a > b ? 1 : 0;
}

export function sortedObject(o) {
  return Object.fromEntries(Object.keys(o).sort(compareStr).map((k) => [k, o[k]]));
}

export function round(x, digits) {
  if (typeof x !== 'number' || !Number.isFinite(x)) throw new TypeError('round needs a finite number');
  if (!Number.isInteger(digits) || digits < 0 || digits > 9) throw new RangeError('digits must be an integer from 0 to 9');
  const f = 10 ** digits;
  return Math.round(x * f) / f;
}

export function sumCounts(list) {
  const total = new Map();
  for (const counts of list) for (const [name, v] of Object.entries(counts)) total.set(name, (total.get(name) ?? 0) + v);
  return sortedObject(Object.fromEntries(total));
}

export function groupBy(items, keyFn) {
  const groups = new Map();
  for (const item of items) {
    const key = String(keyFn(item));
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(item);
  }
  return sortedObject(Object.fromEntries(groups));
}

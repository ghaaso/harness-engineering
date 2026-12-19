function normalize(spec) {
  if (spec === null || typeof spec !== 'object' || Array.isArray(spec)) throw new TypeError('spec must be an object');
  if (typeof spec.name !== 'string' || spec.name === '') throw new TypeError('name must be a non-empty string');
  const out = { max: spec.max ?? null, min: spec.min ?? null, name: spec.name };
  for (const key of ['max', 'min']) if (out[key] !== null && !(Number.isSafeInteger(out[key]) && out[key] >= 0)) throw new TypeError(`${key} must be null or a non-negative integer`);
  if (out.min !== null && out.max !== null && out.min > out.max) throw new RangeError('min must not exceed max');
  return out;
}

function matches(e, s) {
  const v = e.counts[s.name] ?? 0;
  return (s.min === null || v >= s.min) && (s.max === null || v <= s.max);
}

function split(events, spec) {
  if (!Array.isArray(events)) throw new TypeError('events must be an array');
  const s = normalize(spec);
  const matched = [];
  const rest = [];
  for (const e of events) (matches(e, s) ? matched : rest).push(e);
  return { matched, rest };
}

export function byCount(events, spec) {
  return split(events, spec).matched;
}

export function rejectCount(events, spec) {
  return split(events, spec).rest;
}

export function partitionByCount(events, spec) {
  return split(events, spec);
}

export function countCount(events, spec) {
  return split(events, spec).matched.length;
}

export function parseCountSpec(text) {
  if (typeof text !== 'string') throw new TypeError('text must be a string');
  const colon = text.indexOf(':');
  if (colon < 1) throw new TypeError('expected NAME:MIN..MAX');
  const range = text.slice(colon + 1);
  const dots = range.indexOf('..');
  if (dots < 0) throw new TypeError('expected NAME:MIN..MAX');
  const side = (s) => {
    if (s === '') return null;
    if (!/^\d+$/.test(s)) throw new TypeError(`bad number ${s}`);
    return Number(s);
  };
  return normalize({ max: side(range.slice(dots + 2)), min: side(range.slice(0, dots)), name: text.slice(0, colon) });
}

export function describeCountSpec(spec) {
  const s = normalize(spec);
  return `${s.name}:${s.min ?? ''}..${s.max ?? ''}`;
}

export function rangeOf(events, name) {
  if (typeof name !== 'string' || name === '') throw new TypeError('name must be a non-empty string');
  if (events.length === 0) return null;
  const values = events.map((e) => e.counts[name] ?? 0);
  return { max: Math.max(...values), min: Math.min(...values) };
}

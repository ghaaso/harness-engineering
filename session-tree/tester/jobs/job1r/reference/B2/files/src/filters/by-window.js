import { formatTime, parseTime } from '../time.js';
function normalize(spec) {
  if (spec === null || typeof spec !== 'object' || Array.isArray(spec)) throw new TypeError('spec must be an object');
  const out = { from: spec.from ?? null, to: spec.to ?? null };
  for (const key of ['from', 'to']) if (out[key] !== null && !Number.isSafeInteger(out[key])) throw new TypeError(`${key} must be null or a safe integer`);
  if (out.from !== null && out.to !== null && out.from >= out.to) throw new RangeError('from must be before to');
  return out;
}

function matches(e, s) {
  return (s.from === null || s.from <= e.t) && (s.to === null || e.t < s.to);
}

function split(events, spec) {
  if (!Array.isArray(events)) throw new TypeError('events must be an array');
  const s = normalize(spec);
  const matched = [];
  const rest = [];
  for (const e of events) (matches(e, s) ? matched : rest).push(e);
  return { matched, rest };
}

export function byWindow(events, spec) {
  return split(events, spec).matched;
}

export function rejectWindow(events, spec) {
  return split(events, spec).rest;
}

export function partitionByWindow(events, spec) {
  return split(events, spec);
}

export function countWindow(events, spec) {
  return split(events, spec).matched.length;
}

export function parseWindowSpec(text) {
  if (typeof text !== 'string') throw new TypeError('text must be a string');
  const at = text.indexOf('..');
  if (at < 0) throw new TypeError('expected FROM..TO');
  const side = (s) => {
    if (s === '') return null;
    const t = parseTime(s);
    if (t === null) throw new TypeError(`bad time ${s}`);
    return t;
  };
  return normalize({ from: side(text.slice(0, at)), to: side(text.slice(at + 2)) });
}

export function describeWindowSpec(spec) {
  const s = normalize(spec);
  return `${s.from === null ? '' : formatTime(s.from)}..${s.to === null ? '' : formatTime(s.to)}`;
}

export function windowOf(events) {
  if (events.length === 0) return null;
  const ts = events.map((e) => e.t);
  return { from: Math.min(...ts), to: Math.max(...ts) + 1 };
}

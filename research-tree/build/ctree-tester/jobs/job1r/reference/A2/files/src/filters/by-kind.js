import { compareStr } from '../util.js';
function normalize(spec) {
  if (spec === null || typeof spec !== 'object' || Array.isArray(spec)) throw new TypeError('spec must be an object');
  const out = {};
  for (const key of ['exclude', 'include']) {
    const list = spec[key] ?? [];
    if (!Array.isArray(list) || list.some((p) => typeof p !== 'string')) throw new TypeError(`${key} must be an array of strings`);
    out[key] = list;
  }
  return out;
}

function hit(pattern, kind) {
  return pattern.endsWith('*') ? kind.startsWith(pattern.slice(0, -1)) : pattern === kind;
}

function matches(e, s) {
  return (s.include.length === 0 || s.include.some((p) => hit(p, e.kind))) && !s.exclude.some((p) => hit(p, e.kind));
}

function split(events, spec) {
  if (!Array.isArray(events)) throw new TypeError('events must be an array');
  const s = normalize(spec);
  const matched = [];
  const rest = [];
  for (const e of events) (matches(e, s) ? matched : rest).push(e);
  return { matched, rest };
}

export function byKind(events, spec) {
  return split(events, spec).matched;
}

export function rejectKind(events, spec) {
  return split(events, spec).rest;
}

export function partitionByKind(events, spec) {
  return split(events, spec);
}

export function countKind(events, spec) {
  return split(events, spec).matched.length;
}

export function parseKindSpec(text) {
  if (typeof text !== 'string') throw new TypeError('text must be a string');
  const spec = { exclude: [], include: [] };
  if (text === '') return spec;
  for (const item of text.split(',')) {
    const neg = item.startsWith('!');
    const pattern = neg ? item.slice(1) : item;
    if (pattern === '') throw new TypeError('empty pattern');
    spec[neg ? 'exclude' : 'include'].push(pattern);
  }
  return spec;
}

export function describeKindSpec(spec) {
  const s = normalize(spec);
  return [...s.include, ...s.exclude.map((p) => `!${p}`)].join(',');
}

export function kindsOf(events) {
  return [...new Set(events.map((e) => e.kind))].sort(compareStr);
}

import { compareStr, round } from '../util.js';

function events_(v) {
  if (!Array.isArray(v)) throw new TypeError('events must be an array');
  return v;
}

function name_(v) {
  if (typeof v !== 'string' || v === '') throw new TypeError('name must be a non-empty string');
  return v;
}

function posInt(v, what) {
  if (!Number.isInteger(v) || v < 1) throw new RangeError(`${what} must be an integer of at least 1`);
  return v;
}

function ranked(events, name) {
  const list = events_(events)
    .map((e) => ({ id: e.id, t: e.t, value: e.counts[name] ?? 0 }))
    .filter((e) => e.value > 0)
    .sort((a, b) => b.value - a.value || a.t - b.t || compareStr(a.id, b.id));
  return list.map((e, i) => ({ id: e.id, rank: i + 1, value: e.value }));
}

export function topBy(events, name, { limit = 10 } = {}) {
  name_(name);
  posInt(limit, 'limit');
  return ranked(events, name).slice(0, limit);
}

export function topKinds(events, { limit = 10 } = {}) {
  posInt(limit, 'limit');
  const counts = new Map();
  for (const e of events_(events)) counts.set(e.kind, (counts.get(e.kind) ?? 0) + 1);
  return [...counts]
    .map(([kind, count]) => ({ count, kind }))
    .sort((a, b) => b.count - a.count || compareStr(a.kind, b.kind))
    .slice(0, limit);
}

export function shares(events, name) {
  name_(name);
  const sums = new Map();
  let total = 0;
  for (const e of events_(events)) {
    const v = e.counts[name] ?? 0;
    sums.set(e.kind, (sums.get(e.kind) ?? 0) + v);
    total += v;
  }
  if (total === 0) return {};
  const out = {};
  for (const kind of [...sums.keys()].sort(compareStr)) if (sums.get(kind) > 0) out[kind] = round(sums.get(kind) / total, 3);
  return out;
}

export function rankOf(events, name, id) {
  name_(name);
  const hit = ranked(events, name).find((r) => r.id === id);
  return hit ? hit.rank : null;
}

export function histogram(events, name, width) {
  name_(name);
  posInt(width, 'width');
  const bins = new Map();
  for (const e of events_(events)) {
    const from = Math.floor((e.counts[name] ?? 0) / width) * width;
    bins.set(from, (bins.get(from) ?? 0) + 1);
  }
  return [...bins.keys()].sort((a, b) => a - b).map((from) => ({ count: bins.get(from), from, to: from + width }));
}

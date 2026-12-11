import { floorTo, formatTime } from '../time.js';
import { compareStr, round, sortedObject } from '../util.js';

const SECONDS = { day: 86400, hour: 3600, minute: 60 };

function events_(v) {
  if (!Array.isArray(v)) throw new TypeError('events must be an array');
  return v;
}

function name_(v) {
  if (typeof v !== 'string' || v === '') throw new TypeError('name must be a non-empty string');
  return v;
}

function seconds(unit) {
  if (!Object.hasOwn(SECONDS, unit)) throw new RangeError(`unknown unit ${unit}`);
  return SECONDS[unit];
}

export function rateOf(events, name) {
  name_(name);
  let total = 0;
  let min = Infinity;
  let max = -Infinity;
  for (const e of events_(events)) {
    total += e.counts[name] ?? 0;
    min = Math.min(min, e.t);
    max = Math.max(max, e.t);
  }
  const spanMs = events.length === 0 ? 0 : max - min;
  return sortedObject({ rate: spanMs === 0 ? 0 : round(total / (spanMs / 1000), 3), spanMs, total });
}

function raw(events, name, unit) {
  name_(name);
  const secs = seconds(unit);
  const totals = new Map();
  for (const e of events_(events)) {
    const key = formatTime(floorTo(e.t, unit));
    totals.set(key, (totals.get(key) ?? 0) + (e.counts[name] ?? 0));
  }
  return [...totals.keys()].sort(compareStr).map((key) => ({ key, rate: totals.get(key) / secs, total: totals.get(key) }));
}

export function ratesBy(events, name, unit) {
  return raw(events, name, unit).map((r) => ({ key: r.key, rate: round(r.rate, 4), total: r.total }));
}

export function peakRate(events, name, unit) {
  let best = null;
  for (const r of ratesBy(events, name, unit)) if (best === null || r.rate > best.rate) best = r;
  return best;
}

export function trend(events, name, unit) {
  const rates = ratesBy(events, name, unit);
  return rates.slice(1).map((r, i) => ({ change: r.rate > rates[i].rate ? 'up' : r.rate < rates[i].rate ? 'down' : 'same', key: r.key }));
}

export function ewma(events, name, unit, alpha) {
  if (typeof alpha !== 'number') throw new TypeError('alpha must be a number');
  if (!(alpha > 0 && alpha <= 1)) throw new RangeError('alpha must be above 0 and at most 1');
  let value = null;
  return raw(events, name, unit).map((r) => {
    value = value === null ? r.rate : alpha * r.rate + (1 - alpha) * value;
    return { key: r.key, value: round(value, 4) };
  });
}

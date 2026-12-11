import { floorTo, formatTime, parseTime } from '../time.js';
import { compareStr, sumCounts } from '../util.js';

const SIZE = { day: 86400000, hour: 3600000, minute: 60000 };

function unitSize(unit) {
  if (!Object.hasOwn(SIZE, unit)) throw new RangeError(`unknown unit ${unit}`);
  return SIZE[unit];
}

function list(v, what) {
  if (!Array.isArray(v)) throw new TypeError(`${what} must be an array`);
  return v;
}

function checkSize(size) {
  if (!Number.isInteger(size) || size < 1) throw new RangeError('size must be an integer of at least 1');
}

export function perBucket(events, unit) {
  unitSize(unit);
  const groups = new Map();
  for (const e of list(events, 'events')) {
    const key = formatTime(floorTo(e.t, unit));
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(e.counts);
  }
  return [...groups.keys()].sort(compareStr).map((key) => ({ count: groups.get(key).length, counts: sumCounts(groups.get(key)), key }));
}

export function fillGaps(buckets, unit) {
  const size = unitSize(unit);
  list(buckets, 'buckets');
  if (buckets.length === 0) return [];
  const have = new Map(buckets.map((b) => [b.key, b]));
  const keys = buckets.map((b) => b.key).sort(compareStr);
  const out = [];
  for (let t = parseTime(keys[0]); t <= parseTime(keys[keys.length - 1]); t += size) {
    const key = formatTime(t);
    out.push(have.get(key) ?? { count: 0, counts: {}, key });
  }
  return out;
}

export function busiest(buckets) {
  let best = null;
  for (const b of list(buckets, 'buckets')) {
    if (best === null || b.count > best.count || (b.count === best.count && compareStr(b.key, best.key) < 0)) best = b;
  }
  return best;
}

export function movingSum(buckets, size, name) {
  checkSize(size);
  const value = (b) => (name === undefined ? b.count : (b.counts[name] ?? 0));
  return list(buckets, 'buckets').map((b, i) => {
    let sum = 0;
    for (let j = Math.max(0, i - size + 1); j <= i; j += 1) sum += value(buckets[j]);
    return { key: b.key, sum };
  });
}

export function peakWindow(buckets, size) {
  checkSize(size);
  list(buckets, 'buckets');
  if (buckets.length === 0) return null;
  const n = Math.min(size, buckets.length);
  let best = null;
  for (let i = 0; i + n <= buckets.length; i += 1) {
    let count = 0;
    for (let j = i; j < i + n; j += 1) count += buckets[j].count;
    if (best === null || count > best.count) best = { count, from: buckets[i].key, to: buckets[i + n - 1].key };
  }
  return best;
}

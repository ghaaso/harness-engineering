export function top(events, { name, n = 3 } = {}) {
  if (typeof name !== 'string' || name === '') throw new TypeError('name is required');
  if (!Number.isInteger(n) || n < 1) throw new RangeError('n must be an integer of at least 1');
  return events
    .filter((e) => (e.counts[name] ?? 0) > 0)
    .sort((a, b) => b.counts[name] - a.counts[name] || a.t - b.t || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0))
    .slice(0, n)
    .map((e) => ({ id: e.id, time: e.time, value: e.counts[name] }));
}

export function rate(events, { name } = {}) {
  if (typeof name !== 'string' || name === '') throw new TypeError('name is required');
  let total = 0;
  let lo = Infinity;
  let hi = -Infinity;
  for (const e of events) {
    total += e.counts[name] ?? 0;
    lo = Math.min(lo, e.t);
    hi = Math.max(hi, e.t);
  }
  const spanMs = events.length < 2 ? 0 : hi - lo;
  return {
    name,
    perSecond: spanMs === 0 ? null : Math.round((total / (spanMs / 1000)) * 1000) / 1000,
    spanMs,
    total,
  };
}

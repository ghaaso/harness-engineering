export function perMinute(events) {
  const buckets = new Map();
  for (const e of events) {
    const key = new Date(e.t).toISOString().slice(0, 16);
    let b = buckets.get(key);
    if (!b) {
      b = { count: 0, counts: new Map() };
      buckets.set(key, b);
    }
    b.count += 1;
    for (const [n, v] of Object.entries(e.counts)) b.counts.set(n, (b.counts.get(n) ?? 0) + v);
  }
  const sortedEntries = (m) => [...m.entries()].sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0));
  return Object.fromEntries(
    sortedEntries(buckets).map(([key, b]) => [key, { count: b.count, counts: Object.fromEntries(sortedEntries(b.counts)) }]),
  );
}

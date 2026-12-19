function sortedFrom(map) {
  return Object.fromEntries([...map.entries()].sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0)));
}

export function summarize(events) {
  const kinds = new Map();
  const totals = new Map();
  let first = null;
  let last = null;
  for (const e of events) {
    let k = kinds.get(e.kind);
    if (!k) {
      k = { count: 0, counts: new Map() };
      kinds.set(e.kind, k);
    }
    k.count += 1;
    for (const [name, v] of Object.entries(e.counts)) {
      k.counts.set(name, (k.counts.get(name) ?? 0) + v);
      totals.set(name, (totals.get(name) ?? 0) + v);
    }
    if (first === null || e.t < first.t) first = e;
    if (last === null || e.t > last.t) last = e;
  }
  const kindObj = new Map();
  for (const [name, k] of kinds) kindObj.set(name, { count: k.count, counts: sortedFrom(k.counts) });
  return {
    count: events.length,
    first: first ? first.time : null,
    kinds: sortedFrom(kindObj),
    last: last ? last.time : null,
    totals: sortedFrom(totals),
  };
}

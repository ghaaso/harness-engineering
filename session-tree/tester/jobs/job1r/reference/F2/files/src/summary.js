import { sortedObject, sumCounts } from './util.js';

export function summarize(events) {
  const kinds = new Map();
  let first = null;
  let last = null;
  for (const e of events) {
    if (!kinds.has(e.kind)) kinds.set(e.kind, { count: 0, list: [] });
    const k = kinds.get(e.kind);
    k.count += 1;
    k.list.push(e.counts);
    if (first === null || e.t < first.t) first = e;
    if (last === null || e.t >= last.t) last = e;
  }
  const kindObj = {};
  for (const [name, k] of kinds) kindObj[name] = { count: k.count, counts: sumCounts(k.list) };
  return {
    count: events.length,
    first: first ? first.time : null,
    kinds: sortedObject(kindObj),
    last: last ? last.time : null,
    totals: sumCounts(events.map((e) => e.counts)),
  };
}

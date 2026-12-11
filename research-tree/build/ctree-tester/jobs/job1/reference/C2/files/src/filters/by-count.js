export function filterByCount(events, { name, min, max } = {}) {
  if (typeof name !== 'string' || name === '') throw new TypeError('name is required');
  return events.filter((e) => {
    const v = e.counts[name] ?? 0;
    return (min === undefined || v >= min) && (max === undefined || v <= max);
  });
}

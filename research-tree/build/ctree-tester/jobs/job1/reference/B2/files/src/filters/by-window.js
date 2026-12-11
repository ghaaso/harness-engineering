const ISO = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d{1,3})?Z$/;

function bound(value, name) {
  if (value === undefined) return undefined;
  const t = typeof value === 'string' && ISO.test(value) ? Date.parse(value) : NaN;
  if (Number.isNaN(t) || new Date(t).toISOString().slice(0, 10) !== value.slice(0, 10)) throw new RangeError(`bad bound: ${name}`);
  return t;
}

export function filterByWindow(events, { from, to } = {}) {
  const lo = bound(from, 'from');
  const hi = bound(to, 'to');
  return events.filter((e) => (lo === undefined || e.t >= lo) && (hi === undefined || e.t < hi));
}

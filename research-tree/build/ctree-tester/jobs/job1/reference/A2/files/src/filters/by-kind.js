function matches(kind, patterns) {
  return patterns.some((p) => (p.endsWith('.*') ? kind.startsWith(p.slice(0, -1)) : kind === p));
}

export function filterByKind(events, { include, exclude } = {}) {
  return events.filter(
    (e) => (!include || include.length === 0 || matches(e.kind, include)) && !(exclude && matches(e.kind, exclude)),
  );
}

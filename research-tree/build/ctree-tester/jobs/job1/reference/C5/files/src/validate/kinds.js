export function checkKinds(events, allowed) {
  if (!Array.isArray(allowed)) throw new TypeError('allowed must be an array');
  const ok = new Set(allowed);
  return events.filter((e) => !ok.has(e.kind)).map((e) => ({ code: 'unknown-kind', id: e.id, line: e.line }));
}

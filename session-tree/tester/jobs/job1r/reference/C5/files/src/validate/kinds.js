import { compareStr } from '../util.js';

export const KNOWN_KINDS = ['build', 'deploy', 'request'];

function list(v, what) {
  if (!Array.isArray(v)) throw new TypeError(`${what} must be an array`);
  return v;
}

function allowedList(allowed) {
  list(allowed, 'allowed');
  if (allowed.some((a) => typeof a !== 'string')) throw new TypeError('allowed must hold strings');
  return allowed;
}

export function isKnown(kind, allowed = KNOWN_KINDS) {
  return allowedList(allowed).some((a) => (a.endsWith('*') ? kind.startsWith(a.slice(0, -1)) : a === kind));
}

export function checkKinds(events, allowed = KNOWN_KINDS) {
  allowedList(allowed);
  return list(events, 'events')
    .filter((e) => !isKnown(e.kind, allowed))
    .map((e) => ({ code: 'unknown-kind', id: e.id, line: e.line }))
    .sort((a, b) => a.line - b.line);
}

export function unknownKinds(events, allowed = KNOWN_KINDS) {
  allowedList(allowed);
  return [...new Set(list(events, 'events').map((e) => e.kind).filter((k) => !isKnown(k, allowed)))].sort(compareStr);
}

function distance(a, b) {
  let prev = Array.from({ length: b.length + 1 }, (_, j) => j);
  for (let i = 1; i <= a.length; i += 1) {
    const cur = [i];
    for (let j = 1; j <= b.length; j += 1) cur[j] = Math.min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
    prev = cur;
  }
  return prev[b.length];
}

export function suggest(kind, allowed = KNOWN_KINDS) {
  if (isKnown(kind, allowed)) return null;
  let best = null;
  let bestD = Infinity;
  for (const name of [...allowed].filter((a) => !a.endsWith('*')).sort(compareStr)) {
    const d = distance(kind, name);
    if (d < bestD) {
      best = name;
      bestD = d;
    }
  }
  return bestD <= 2 ? best : null;
}

export function kindReport(events, allowed = KNOWN_KINDS) {
  allowedList(allowed);
  const kinds = new Map();
  let known = 0;
  let unknown = 0;
  for (const e of list(events, 'events')) {
    const ok = isKnown(e.kind, allowed);
    if (ok) known += 1;
    else unknown += 1;
    if (!kinds.has(e.kind)) kinds.set(e.kind, { count: 0, known: ok });
    kinds.get(e.kind).count += 1;
  }
  return { kinds: Object.fromEntries([...kinds].sort((a, b) => compareStr(a[0], b[0]))), known, unknown };
}

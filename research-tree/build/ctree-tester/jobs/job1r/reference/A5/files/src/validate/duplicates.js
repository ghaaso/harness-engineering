import { compareStr } from '../util.js';

function list(v) {
  if (!Array.isArray(v)) throw new TypeError('events must be an array');
  return v;
}

export function checkDuplicates(events) {
  const seen = new Set();
  const problems = [];
  for (const e of list(events)) {
    if (seen.has(e.id)) problems.push({ code: 'duplicate-id', id: e.id, line: e.line });
    seen.add(e.id);
  }
  return problems.sort((a, b) => a.line - b.line);
}

export function duplicateGroups(events) {
  const groups = new Map();
  for (const e of list(events)) {
    if (!groups.has(e.id)) groups.set(e.id, []);
    groups.get(e.id).push(e.line);
  }
  return [...groups]
    .filter(([, lines]) => lines.length > 1)
    .map(([id, lines]) => ({ count: lines.length, id, lines: [...lines].sort((a, b) => a - b) }))
    .sort((a, b) => compareStr(a.id, b.id));
}

export function uniqueEvents(events) {
  const seen = new Set();
  return list(events).filter((e) => (seen.has(e.id) ? false : (seen.add(e.id), true)));
}

export function dedupe(events, keep = 'first') {
  if (keep !== 'first' && keep !== 'last') throw new RangeError('keep must be first or last');
  if (keep === 'first') return uniqueEvents(events);
  const last = new Map();
  list(events).forEach((e, i) => last.set(e.id, i));
  return events.filter((e, i) => last.get(e.id) === i);
}

export function isUnique(events) {
  return uniqueEvents(events).length === events.length;
}

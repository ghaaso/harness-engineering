import { parseTime } from './time.js';
import { sortedObject } from './util.js';

function validCounts(c) {
  if (c === null || typeof c !== 'object' || Array.isArray(c)) return false;
  return Object.values(c).every((v) => Number.isSafeInteger(v) && v >= 0);
}

export function parseLog(text) {
  const events = [];
  const errors = [];
  String(text).split('\n').forEach((raw, i) => {
    const line = i + 1;
    const s = raw.endsWith('\r') ? raw.slice(0, -1) : raw;
    if (s.trim() === '') return;
    let v;
    try {
      v = JSON.parse(s);
    } catch {
      errors.push({ code: 'bad-json', line });
      return;
    }
    if (v === null || typeof v !== 'object' || Array.isArray(v)) {
      errors.push({ code: 'bad-json', line });
      return;
    }
    for (const f of ['id', 'time', 'kind']) {
      if (typeof v[f] !== 'string' || v[f] === '') {
        errors.push({ code: 'missing-field', line });
        return;
      }
    }
    const t = parseTime(v.time);
    if (t === null) {
      errors.push({ code: 'bad-time', line });
      return;
    }
    const counts = v.counts === undefined ? {} : v.counts;
    if (!validCounts(counts)) {
      errors.push({ code: 'bad-counts', line });
      return;
    }
    events.push({ counts: sortedObject(counts), id: v.id, kind: v.kind, line, t, time: v.time });
  });
  return { errors, events };
}

import { parseLog } from '../parse.js';
import { floorTo, formatTime } from '../time.js';
import { compareStr, round, sortedObject } from '../util.js';

export function readRequests(text) {
  const parsed = parseLog(text);
  const errors = [...parsed.errors];
  const records = [];
  for (const e of parsed.events) {
    if (e.kind !== 'request') continue;
    const req = e.counts.calls;
    const opt = e.counts.errors ?? 0;
    if (req === undefined || req < 1 || opt > req) {
      errors.push({ code: 'bad-counts', line: e.line });
      continue;
    }
    records.push(sortedObject({ good: req - opt, errors: opt, calls: req, retries: e.counts.retries ?? 0, id: e.id, rate: round(opt / req, 4), t: e.t, time: e.time }));
  }
  errors.sort((a, b) => a.line - b.line);
  records.sort((a, b) => a.t - b.t || compareStr(a.id, b.id));
  return { errors, records };
}

export function describeRequest(r) {
  return `${r.id}: ${r.good}/${r.calls} good, ${((r.errors / r.calls) * 100).toFixed(1)}% errors`;
}

export function summarizeRequests(records) {
  let errorsTotal = 0;
  let callsTotal = 0;
  let retriesTotal = 0;
  let worst = null;
  for (const r of records) {
    errorsTotal += r.errors;
    callsTotal += r.calls;
    retriesTotal += r.retries;
    if (worst === null || r.rate > worst.rate || (r.rate === worst.rate && compareStr(r.id, worst.id) < 0)) worst = r;
  }
  return sortedObject({ errorsTotal, callsTotal, retriesTotal, count: records.length, rate: callsTotal === 0 ? 0 : round(errorsTotal / callsTotal, 4), worst: worst ? worst.id : null });
}

export function groupRequests(records, unit) {
  if (unit !== 'hour' && unit !== 'day') throw new RangeError(`unknown unit ${unit}`);
  const groups = new Map();
  for (const r of records) {
    const key = formatTime(floorTo(r.t, unit));
    if (!groups.has(key)) groups.set(key, { errors: 0, calls: 0, count: 0, key });
    const g = groups.get(key);
    g.errors += r.errors;
    g.calls += r.calls;
    g.count += 1;
  }
  return [...groups.values()].sort((a, b) => compareStr(a.key, b.key)).map(sortedObject);
}

export function requestToLine(r) {
  const counts = { calls: r.calls };
  if (r.errors !== 0) counts.errors = r.errors;
  if (r.retries !== 0) counts.retries = r.retries;
  return JSON.stringify({ counts: sortedObject(counts), id: r.id, kind: 'request', time: r.time });
}

import { parseLog } from '../parse.js';
import { floorTo, formatTime } from '../time.js';
import { compareStr, round, sortedObject } from '../util.js';

export function readBuilds(text) {
  const parsed = parseLog(text);
  const errors = [...parsed.errors];
  const records = [];
  for (const e of parsed.events) {
    if (e.kind !== 'build') continue;
    const req = e.counts.targets;
    const opt = e.counts.cached ?? 0;
    if (req === undefined || req < 1 || opt > req) {
      errors.push({ code: 'bad-counts', line: e.line });
      continue;
    }
    records.push(sortedObject({ built: req - opt, cached: opt, targets: req, ms: e.counts.ms ?? 0, id: e.id, rate: round(opt / req, 2), t: e.t, time: e.time }));
  }
  errors.sort((a, b) => a.line - b.line);
  records.sort((a, b) => a.t - b.t || compareStr(a.id, b.id));
  return { errors, records };
}

export function describeBuild(r) {
  return `${r.id}: ${r.built}/${r.targets} built, ${((r.cached / r.targets) * 100).toFixed(1)}% cached`;
}

export function summarizeBuilds(records) {
  let cachedTotal = 0;
  let targetsTotal = 0;
  let msTotal = 0;
  let worst = null;
  for (const r of records) {
    cachedTotal += r.cached;
    targetsTotal += r.targets;
    msTotal += r.ms;
    if (worst === null || r.rate > worst.rate || (r.rate === worst.rate && compareStr(r.id, worst.id) < 0)) worst = r;
  }
  return sortedObject({ cachedTotal, targetsTotal, msTotal, count: records.length, rate: targetsTotal === 0 ? 0 : round(cachedTotal / targetsTotal, 2), worst: worst ? worst.id : null });
}

export function groupBuilds(records, unit) {
  if (unit !== 'hour' && unit !== 'day') throw new RangeError(`unknown unit ${unit}`);
  const groups = new Map();
  for (const r of records) {
    const key = formatTime(floorTo(r.t, unit));
    if (!groups.has(key)) groups.set(key, { cached: 0, targets: 0, count: 0, key });
    const g = groups.get(key);
    g.cached += r.cached;
    g.targets += r.targets;
    g.count += 1;
  }
  return [...groups.values()].sort((a, b) => compareStr(a.key, b.key)).map(sortedObject);
}

export function buildToLine(r) {
  const counts = { targets: r.targets };
  if (r.cached !== 0) counts.cached = r.cached;
  if (r.ms !== 0) counts.ms = r.ms;
  return JSON.stringify({ counts: sortedObject(counts), id: r.id, kind: 'build', time: r.time });
}

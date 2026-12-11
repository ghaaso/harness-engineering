import { parseLog } from '../parse.js';
import { floorTo, formatTime } from '../time.js';
import { compareStr, round, sortedObject } from '../util.js';

export function readDeploys(text) {
  const parsed = parseLog(text);
  const errors = [...parsed.errors];
  const records = [];
  for (const e of parsed.events) {
    if (e.kind !== 'deploy') continue;
    const req = e.counts.files;
    const opt = e.counts.failed ?? 0;
    if (req === undefined || req < 1 || opt > req) {
      errors.push({ code: 'bad-counts', line: e.line });
      continue;
    }
    records.push(sortedObject({ ok: req - opt, failed: opt, files: req, secs: e.counts.secs ?? 0, id: e.id, rate: round(opt / req, 3), t: e.t, time: e.time }));
  }
  errors.sort((a, b) => a.line - b.line);
  records.sort((a, b) => a.t - b.t || compareStr(a.id, b.id));
  return { errors, records };
}

export function describeDeploy(r) {
  return `${r.id}: ${r.ok}/${r.files} ok, ${((r.failed / r.files) * 100).toFixed(1)}% failed`;
}

export function summarizeDeploys(records) {
  let failedTotal = 0;
  let filesTotal = 0;
  let secsTotal = 0;
  let worst = null;
  for (const r of records) {
    failedTotal += r.failed;
    filesTotal += r.files;
    secsTotal += r.secs;
    if (worst === null || r.rate > worst.rate || (r.rate === worst.rate && compareStr(r.id, worst.id) < 0)) worst = r;
  }
  return sortedObject({ failedTotal, filesTotal, secsTotal, count: records.length, rate: filesTotal === 0 ? 0 : round(failedTotal / filesTotal, 3), worst: worst ? worst.id : null });
}

export function groupDeploys(records, unit) {
  if (unit !== 'hour' && unit !== 'day') throw new RangeError(`unknown unit ${unit}`);
  const groups = new Map();
  for (const r of records) {
    const key = formatTime(floorTo(r.t, unit));
    if (!groups.has(key)) groups.set(key, { failed: 0, files: 0, count: 0, key });
    const g = groups.get(key);
    g.failed += r.failed;
    g.files += r.files;
    g.count += 1;
  }
  return [...groups.values()].sort((a, b) => compareStr(a.key, b.key)).map(sortedObject);
}

export function deployToLine(r) {
  const counts = { files: r.files };
  if (r.failed !== 0) counts.failed = r.failed;
  if (r.secs !== 0) counts.secs = r.secs;
  return JSON.stringify({ counts: sortedObject(counts), id: r.id, kind: 'deploy', time: r.time });
}

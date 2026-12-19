import { parseLog } from '../parse.js';

function byTimeThenId(a, b) {
  return a.t - b.t || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0);
}

export function readDeploys(text) {
  const parsed = parseLog(text);
  const errors = [...parsed.errors];
  const records = [];
  for (const e of parsed.events) {
    if (e.kind !== 'deploy') continue;
    const files = e.counts.files;
    const failed = e.counts.failed ?? 0;
    if (files === undefined || files < 1 || failed > files) {
      errors.push({ code: 'bad-counts', line: e.line });
      continue;
    }
    records.push({
      failed,
      files,
      id: e.id,
      ok: files - failed,
      rate: Math.round((failed / files) * 1000) / 1000,
      t: e.t,
      time: e.time,
    });
  }
  records.sort(byTimeThenId);
  errors.sort((a, b) => a.line - b.line);
  return { errors, records };
}

export function describeDeploy(r) {
  return `${r.id}: ${r.ok}/${r.files} ok, ${(r.rate * 100).toFixed(1)}% failed`;
}

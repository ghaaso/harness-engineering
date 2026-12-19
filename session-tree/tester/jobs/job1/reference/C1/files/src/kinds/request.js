import { parseLog } from '../parse.js';

function byTimeThenId(a, b) {
  return a.t - b.t || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0);
}

export function readRequests(text) {
  const parsed = parseLog(text);
  const errors = [...parsed.errors];
  const records = [];
  for (const e of parsed.events) {
    if (e.kind !== 'request') continue;
    const calls = e.counts.calls;
    const failed = e.counts.errors ?? 0;
    if (calls === undefined || calls < 1 || failed > calls) {
      errors.push({ code: 'bad-counts', line: e.line });
      continue;
    }
    records.push({
      calls,
      errors: failed,
      id: e.id,
      ok: calls - failed,
      rate: Math.round((failed / calls) * 1000) / 1000,
      retries: e.counts.retries ?? 0,
      t: e.t,
      time: e.time,
    });
  }
  records.sort(byTimeThenId);
  errors.sort((a, b) => a.line - b.line);
  return { errors, records };
}

export function describeRequest(r) {
  return `${r.id}: ${r.ok}/${r.calls} ok, ${(r.rate * 100).toFixed(1)}% errors`;
}

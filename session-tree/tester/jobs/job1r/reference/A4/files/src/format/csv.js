import { compareStr } from '../util.js';

export function csvField(value) {
  const s = String(value);
  return /[",\r\n]/.test(s) ? `"${s.replaceAll('"', '""')}"` : s;
}

const row = (fields) => `${fields.map(csvField).join(',')}\n`;

export function formatCsv(summary) {
  const names = Object.keys(summary.totals).sort(compareStr);
  const lines = [row(['kind', 'count', ...names])];
  for (const k of Object.keys(summary.kinds).sort(compareStr)) {
    const kind = summary.kinds[k];
    lines.push(row([k, kind.count, ...names.map((n) => kind.counts[n] ?? 0)]));
  }
  lines.push(row(['*', summary.count, ...names.map((n) => summary.totals[n])]));
  return lines.join('');
}

export function formatCsvEvents(events) {
  const names = [...new Set(events.flatMap((e) => Object.keys(e.counts)))].sort(compareStr);
  return [row(['id', 'time', 'kind', ...names]), ...events.map((e) => row([e.id, e.time, e.kind, ...names.map((n) => e.counts[n] ?? 0)]))].join('');
}

export function formatCsvProblems(problems) {
  return [row(['line', 'code', 'id']), ...problems.map((p) => row([p.line, p.code, p.id]))].join('');
}

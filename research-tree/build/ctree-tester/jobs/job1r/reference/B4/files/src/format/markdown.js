import { compareStr } from '../util.js';

export function mdCell(value) {
  return String(value).replaceAll('|', '\\|').replace(/\r\n|\n|\r/g, ' ');
}

const row = (cells) => `| ${cells.map(mdCell).join(' | ')} |\n`;
const rule = (aligns) => `| ${aligns.join(' | ')} |\n`;

export function formatMarkdown(summary) {
  const names = Object.keys(summary.totals).sort(compareStr);
  const out = [row(['kind', 'count', ...names]), rule(['---', ...['---:', ...names.map(() => '---:')]])];
  for (const k of Object.keys(summary.kinds).sort(compareStr)) {
    const kind = summary.kinds[k];
    out.push(row([k, kind.count, ...names.map((n) => kind.counts[n] ?? 0)]));
  }
  out.push(row(['**all**', summary.count, ...names.map((n) => summary.totals[n])]));
  return out.join('');
}

export function formatMarkdownEvents(events) {
  const names = [...new Set(events.flatMap((e) => Object.keys(e.counts)))].sort(compareStr);
  return [
    row(['id', 'time', 'kind', ...names]),
    rule(['---', '---', '---', ...names.map(() => '---:')]),
    ...events.map((e) => row([e.id, e.time, e.kind, ...names.map((n) => e.counts[n] ?? 0)])),
  ].join('');
}

export function formatMarkdownProblems(problems) {
  return [row(['line', 'code', 'id']), rule(['---:', '---', '---']), ...problems.map((p) => row([p.line, p.code, p.id]))].join('');
}

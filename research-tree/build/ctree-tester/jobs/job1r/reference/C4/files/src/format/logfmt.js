import { compareStr } from '../util.js';

export function logfmtValue(value) {
  const s = String(value);
  if (s !== '' && !/[ ="\\\r\n]/.test(s)) return s;
  return `"${s.replaceAll('\\', '\\\\').replaceAll('"', '\\"').replaceAll('\n', '\\n').replaceAll('\r', '\\r')}"`;
}

const line = (pairs) => `${pairs.map(([k, v]) => `${logfmtValue(k)}=${logfmtValue(v)}`).join(' ')}\n`;
const counts = (c) => Object.keys(c).sort(compareStr).map((n) => [n, c[n]]);

export function formatLogfmt(summary) {
  const out = Object.keys(summary.kinds).sort(compareStr).map((k) => line([['kind', k], ['count', summary.kinds[k].count], ...counts(summary.kinds[k].counts)]));
  out.push(line([['kind', '*'], ['count', summary.count], ['first', summary.first ?? '-'], ['last', summary.last ?? '-'], ...counts(summary.totals)]));
  return out.join('');
}

export function formatLogfmtEvents(events) {
  return events.map((e) => line([['id', e.id], ['time', e.time], ['kind', e.kind], ...counts(e.counts)])).join('');
}

export function formatLogfmtProblems(problems) {
  return problems.map((p) => line([['line', p.line], ['code', p.code], ['id', p.id]])).join('');
}

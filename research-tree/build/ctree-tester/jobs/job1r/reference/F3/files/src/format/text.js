import { compareStr } from '../util.js';

export function formatText(summary) {
  const lines = [`events: ${summary.count}`, `first: ${summary.first ?? '-'}`, `last: ${summary.last ?? '-'}`];
  for (const k of Object.keys(summary.kinds).sort(compareStr)) lines.push(`kind ${k}: ${summary.kinds[k].count}`);
  for (const n of Object.keys(summary.totals).sort(compareStr)) lines.push(`total ${n}: ${summary.totals[n]}`);
  return `${lines.join('\n')}\n`;
}

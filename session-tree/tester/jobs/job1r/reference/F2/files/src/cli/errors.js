
import { compareStr, sortedObject } from '../util.js';
import { parseArgs } from './args.js';
import { usage } from './common.js';
import { parseLog } from '../parse.js';

const COLUMNS = ["line","code"];
const NUMERIC = ["line"];


function rows(events, o) {
  return events.errors.filter((e) => !o.code || e.code === o.code);
}

const whole = (min) => (v) => (/^\d+$/.test(v) && Number(v) >= min ? Number(v) : undefined);
const field = (v) => (/[",\r\n]/.test(v) ? `"${v.replaceAll('"', '""')}"` : v);

export function run(args, io) {
  const p = parseArgs(args, {
    flags: ['count', 'desc', 'header', 'strict'],
    options: {
      columns: (v) => (v.split(',').every((c, i, all) => COLUMNS.includes(c) && all.indexOf(c) === i) ? v.split(',') : undefined),
      format: (v) => (v === 'text' || v === 'json' || v === 'csv' ? v : undefined),
      limit: whole(1),
      offset: whole(0),
      sort: (v) => (COLUMNS.includes(v) ? v : undefined),
      code: (v) => (['bad-json', 'missing-field', 'bad-time', 'bad-counts'].includes(v) ? v : undefined),
    },
  });
  if (p.error) return usage(io, 'errors', p.error);
  const o = p.opts;
  if (o.desc && !o.sort) return usage(io, 'errors', '--desc needs --sort');

  let text;
  try {
    text = io.readText(p.files[0]);
  } catch {
    return usage(io, 'errors', `cannot read ${p.files[0]}`);
  }
  const parsed = parseLog(text);
  for (const e of parsed.errors) io.err(`line ${e.line}: ${e.code}\n`);
  if (o.strict && parsed.errors.length > 0) return 3;
  const events = parsed;
  let list = rows(events, o).map((row, i) => [row, i]);
  if (o.sort) {
    const sign = o.desc ? -1 : 1;
    const num = NUMERIC.includes(o.sort);
    list.sort((a, b) => sign * (num ? a[0][o.sort] - b[0][o.sort] : compareStr(String(a[0][o.sort]), String(b[0][o.sort]))) || a[1] - b[1]);
  }
  list = list.map(([row]) => row).slice(o.offset ?? 0);
  if (o.limit) list = list.slice(0, o.limit);
  const shown = o.columns ?? COLUMNS;
  const pick = (row) => Object.fromEntries(shown.map((c) => [c, row[c]]));
  if (o.count) {
    io.out(o.format === 'json' ? `${JSON.stringify({ count: list.length }, null, 2)}\n` : `${list.length}\n`);
    return 0;
  }
  if (o.format === 'json') {
    io.out(`${JSON.stringify(list.map((row) => sortedObject(pick(row))), null, 2)}\n`);
    return 0;
  }
  const sep = o.format === 'csv' ? ',' : '\t';
  const cell = o.format === 'csv' ? (v) => field(String(v)) : (v) => String(v);
  if (o.header) io.out(`${shown.map(cell).join(sep)}\n`);
  for (const row of list) io.out(`${shown.map((c) => cell(row[c])).join(sep)}\n`);
  return 0;
}

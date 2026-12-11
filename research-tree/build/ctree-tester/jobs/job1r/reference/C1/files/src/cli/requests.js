import { readRequests, summarizeRequests } from '../kinds/request.js';
import { formatJson } from '../format/json.js';

import { compareStr, sortedObject } from '../util.js';
import { parseArgs } from './args.js';
import { usage } from './common.js';

const COLUMNS = ["id","time","calls","errors","rate"];
const NUMERIC = ["calls","errors","rate"];


function rows(events, o) {
  let list = events.records;
  if (o['min-rate'] !== undefined) list = list.filter((r) => r.rate >= o['min-rate']);
  if (o.worst) {
    const w = summarizeRequests(events.records).worst;
    list = list.filter((r) => r.id === w);
  }
  return list.map((r) => ({ id: r.id, time: r.time, calls: r.calls, errors: r.errors, rate: r.rate }));
}

const whole = (min) => (v) => (/^\d+$/.test(v) && Number(v) >= min ? Number(v) : undefined);
const field = (v) => (/[",\r\n]/.test(v) ? `"${v.replaceAll('"', '""')}"` : v);

export function run(args, io) {
  const p = parseArgs(args, {
    flags: ['count', 'desc', 'header', 'strict', 'worst'],
    options: {
      columns: (v) => (v.split(',').every((c, i, all) => COLUMNS.includes(c) && all.indexOf(c) === i) ? v.split(',') : undefined),
      format: (v) => (v === 'text' || v === 'json' || v === 'csv' ? v : undefined),
      limit: whole(1),
      offset: whole(0),
      sort: (v) => (COLUMNS.includes(v) ? v : undefined),
      'min-rate': (v) => (/^(0|1|0\.\d+|1\.0+)$/.test(v) ? Number(v) : undefined),
    },
  });
  if (p.error) return usage(io, 'requests', p.error);
  const o = p.opts;
  if (o.desc && !o.sort) return usage(io, 'requests', '--desc needs --sort');

  let text;
  try {
    text = io.readText(p.files[0]);
  } catch {
    return usage(io, 'requests', `cannot read ${p.files[0]}`);
  }
  const parsed = readRequests(text);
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
    io.out(o.format === 'json' ? formatJson({ count: list.length }) : `${list.length}\n`);
    return 0;
  }
  if (o.format === 'json') {
    io.out(formatJson(list.map((row) => sortedObject(pick(row)))));
    return 0;
  }
  const sep = o.format === 'csv' ? ',' : '\t';
  const cell = o.format === 'csv' ? (v) => field(String(v)) : (v) => String(v);
  if (o.header) io.out(`${shown.map(cell).join(sep)}\n`);
  for (const row of list) io.out(`${shown.map((c) => cell(row[c])).join(sep)}\n`);
  return 0;
}

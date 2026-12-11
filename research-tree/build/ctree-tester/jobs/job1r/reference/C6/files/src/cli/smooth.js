import { ewma } from '../agg/rate.js';
import { formatJson } from '../format/json.js';

import { compareStr, sortedObject } from '../util.js';
import { parseArgs } from './args.js';
import { loadEvents, usage } from './common.js';

const COLUMNS = ["key","value"];
const NUMERIC = ["value"];


function rows(events, o) {
  return ewma(events, o.by, o.unit ?? 'minute', o.alpha).map((r) => ({ key: r.key, value: r.value }));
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
      alpha: (v) => (/^(1|1\.0+|0\.\d*[1-9]\d*)$/.test(v) ? Number(v) : undefined),
      by: (v) => (v === '' ? undefined : v),
      unit: (v) => (['day', 'hour', 'minute'].includes(v) ? v : undefined),
    },
  });
  if (p.error) return usage(io, 'smooth', p.error);
  const o = p.opts;
  if (o.desc && !o.sort) return usage(io, 'smooth', '--desc needs --sort');
  if (o.by === undefined) return usage(io, 'smooth', '--by is required');
  if (o.alpha === undefined) return usage(io, 'smooth', '--alpha is required');
  const r = loadEvents(io, p.files[0], o.strict);
  if (r.message) return usage(io, 'smooth', r.message);
  if (r.code) return r.code;
  const events = r.events;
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

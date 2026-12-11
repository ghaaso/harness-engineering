import { busiest, perBucket } from '../agg/per-bucket.js';
import { byKind, parseKindSpec } from '../filters/by-kind.js';
import { formatJson } from '../format/json.js';
import { compareStr } from '../util.js';
import { parseArgs } from './args.js';
import { loadEvents, usage } from './common.js';

const UNITS = ['day', 'hour', 'minute'];

function readSpec(text) {
  try {
    return parseKindSpec(text);
  } catch {
    return undefined;
  }
}

export function run(args, io) {
  const p = parseArgs(args, {
    flags: ['busiest', 'strict'],
    options: {
      format: (v) => (v === 'text' || v === 'json' ? v : undefined),
      min: (v) => (/^\d+$/.test(v) && Number(v) >= 1 ? Number(v) : undefined),
      only: readSpec,
      per: (v) => (UNITS.includes(v) ? v : undefined),
    },
  });
  if (p.error) return usage(io, 'kinds', p.error);
  if (p.opts.busiest && !p.opts.per) return usage(io, 'kinds', '--busiest needs --per');
  const r = loadEvents(io, p.files[0], p.opts.strict);
  if (r.message) return usage(io, 'kinds', r.message);
  if (r.code) return r.code;
  const events = p.opts.only ? byKind(r.events, p.opts.only) : r.events;
  let rows;
  if (p.opts.per) {
    rows = perBucket(events, p.opts.per);
  } else {
    const counts = new Map();
    for (const e of events) counts.set(e.kind, (counts.get(e.kind) ?? 0) + 1);
    rows = [...counts].map(([kind, count]) => ({ count, kind })).sort((a, b) => b.count - a.count || compareStr(a.kind, b.kind));
  }
  if (p.opts.min) rows = rows.filter((x) => x.count >= p.opts.min);
  if (p.opts.busiest) {
    const best = busiest(rows);
    rows = best ? [best] : [];
  }
  rows = rows.map((x) => (p.opts.per ? { count: x.count, key: x.key } : x));
  if (p.opts.format === 'json') io.out(formatJson(rows));
  else for (const x of rows) io.out(`${x.kind ?? x.key}\t${x.count}\n`);
  return 0;
}

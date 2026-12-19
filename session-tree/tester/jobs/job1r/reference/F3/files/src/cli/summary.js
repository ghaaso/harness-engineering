import { formatNames, formatWith } from '../format/index.js';
import { summarize } from '../summary.js';
import { parseArgs } from './args.js';
import { loadEvents, usage } from './common.js';

export function parseNames(raw) {
  const names = raw.split(',');
  return names.some((n) => n === '') ? undefined : names;
}

export function run(args, io) {
  const p = parseArgs(args, {
    flags: ['strict'],
    options: { format: (v) => (formatNames().includes(v) ? v : undefined), only: parseNames },
  });
  if (p.error) return usage(io, 'summary', p.error);
  const r = loadEvents(io, p.files[0], p.opts.strict);
  if (r.message) return usage(io, 'summary', r.message);
  if (r.code) return r.code;
  const events = p.opts.only ? r.events.filter((e) => p.opts.only.includes(e.kind)) : r.events;
  io.out(formatWith(p.opts.format ?? 'json', summarize(events)));
  return 0;
}

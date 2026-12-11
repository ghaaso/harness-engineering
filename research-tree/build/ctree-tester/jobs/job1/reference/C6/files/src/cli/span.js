import { summarize } from '../summary.js';
import { loadEvents, parseArgs, printJson, usage } from './common.js';

function span(events) {
  if (events.length === 0) return { first: null, last: null, ms: 0 };
  const s = summarize(events);
  return { first: s.first, last: s.last, ms: Date.parse(s.last) - Date.parse(s.first) };
}

export function run(args, io) {
  const p = parseArgs(args, { flags: ['strict', 'by-kind'] });
  if (p.error) return usage(io, 'span', p.error);
  const r = loadEvents(io, p.file, p.opts.strict);
  if (r.message) return usage(io, 'span', r.message);
  if (r.code) return r.code;
  if (!p.opts['by-kind']) {
    printJson(io, span(r.events));
    return 0;
  }
  const groups = new Map();
  for (const e of r.events) groups.set(e.kind, [...(groups.get(e.kind) ?? []), e]);
  const out = Object.fromEntries([...groups.keys()].sort().map((k) => [k, span(groups.get(k))]));
  printJson(io, out);
  return 0;
}

import { summarize } from '../summary.js';
import { loadEvents, parseArgs, printJson, usage } from './common.js';

export function run(args, io) {
  const p = parseArgs(args, { flags: ['strict'] });
  if (p.error) return usage(io, 'summary', p.error);
  const r = loadEvents(io, p.file, p.opts.strict);
  if (r.message) return usage(io, 'summary', r.message);
  if (r.code) return r.code;
  printJson(io, summarize(r.events));
  return 0;
}

import { formatText } from '../format/text.js';
import { summarize } from '../summary.js';
import { loadEvents, parseArgs, printJson, usage } from './common.js';

const formats = { format: (v) => (v === 'json' || v === 'text' ? v : undefined) };

export function run(args, io) {
  const p = parseArgs(args, { flags: ['strict'], options: formats });
  if (p.error) return usage(io, 'summary', p.error);
  const r = loadEvents(io, p.file, p.opts.strict);
  if (r.message) return usage(io, 'summary', r.message);
  if (r.code) return r.code;
  const s = summarize(r.events);
  if (p.opts.format === 'text') io.out(formatText(s));
  else printJson(io, s);
  return 0;
}

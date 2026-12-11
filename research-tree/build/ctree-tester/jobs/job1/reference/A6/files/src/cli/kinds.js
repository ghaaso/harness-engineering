import { summarize } from '../summary.js';
import { loadEvents, parseArgs, usage } from './common.js';

const options = { min: (v) => (/^\d+$/.test(v) && Number(v) >= 1 ? Number(v) : undefined) };

export function run(args, io) {
  const p = parseArgs(args, { flags: ['strict'], options });
  if (p.error) return usage(io, 'kinds', p.error);
  const r = loadEvents(io, p.file, p.opts.strict);
  if (r.message) return usage(io, 'kinds', r.message);
  if (r.code) return r.code;
  const { kinds } = summarize(r.events);
  const rows = Object.keys(kinds)
    .map((k) => [k, kinds[k].count])
    .filter(([, c]) => c >= (p.opts.min ?? 1))
    .sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0));
  for (const [k, c] of rows) io.out(`${k}\t${c}\n`);
  return 0;
}

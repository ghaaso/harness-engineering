import { runValidators, validatorNames } from '../validate/index.js';
import { parseArgs } from './args.js';
import { loadEvents, usage } from './common.js';

export function run(args, io) {
  const known = validatorNames();
  const p = parseArgs(args, {
    flags: ['strict'],
    options: {
      validators: (v) => {
        const names = v.split(',');
        return names.every((n) => known.includes(n)) ? names : undefined;
      },
    },
  });
  if (p.error) return usage(io, 'check', p.error);
  const r = loadEvents(io, p.files[0], p.opts.strict);
  if (r.message) return usage(io, 'check', r.message);
  if (r.code) return r.code;
  for (const pr of runValidators(r.events, p.opts.validators)) io.out(`line ${pr.line}: ${pr.code} ${pr.id}\n`);
  return 0;
}

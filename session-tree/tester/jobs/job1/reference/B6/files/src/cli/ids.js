import { loadEvents, parseArgs, usage } from './common.js';

const options = {
  kind: (v) => v,
  limit: (v) => (/^\d+$/.test(v) && Number(v) >= 1 ? Number(v) : undefined),
};

export function run(args, io) {
  const p = parseArgs(args, { flags: ['strict'], options });
  if (p.error) return usage(io, 'ids', p.error);
  const r = loadEvents(io, p.file, p.opts.strict);
  if (r.message) return usage(io, 'ids', r.message);
  if (r.code) return r.code;
  let list = r.events.filter((e) => p.opts.kind === undefined || e.kind === p.opts.kind);
  list = [...list].sort((a, b) => a.t - b.t || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
  if (p.opts.limit !== undefined) list = list.slice(0, p.opts.limit);
  for (const e of list) io.out(`${e.id}\n`);
  return 0;
}

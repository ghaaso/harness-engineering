import { topBy } from '../agg/top.js';
import { byWindow, parseWindowSpec } from '../filters/by-window.js';
import { formatJson } from '../format/json.js';
import { compareStr } from '../util.js';
import { parseArgs } from './args.js';
import { loadEvents, usage } from './common.js';

function readWindow(text) {
  try {
    return parseWindowSpec(text);
  } catch {
    return undefined;
  }
}

export function run(args, io) {
  const p = parseArgs(args, {
    flags: ['strict'],
    options: {
      by: (v) => (v === '' ? undefined : v),
      format: (v) => (v === 'text' || v === 'json' ? v : undefined),
      kind: (v) => v,
      top: (v) => (/^\d+$/.test(v) && Number(v) >= 1 ? Number(v) : undefined),
      window: readWindow,
    },
  });
  if (p.error) return usage(io, 'ids', p.error);
  if ((p.opts.top === undefined) !== (p.opts.by === undefined)) return usage(io, 'ids', '--top and --by go together');
  const r = loadEvents(io, p.files[0], p.opts.strict);
  if (r.message) return usage(io, 'ids', r.message);
  if (r.code) return r.code;
  let events = r.events;
  if (p.opts.kind !== undefined) events = events.filter((e) => e.kind === p.opts.kind);
  if (p.opts.window) events = byWindow(events, p.opts.window);
  const json = p.opts.format === 'json';
  if (p.opts.top !== undefined) {
    const rows = topBy(events, p.opts.by, { limit: p.opts.top });
    if (json) io.out(formatJson(rows));
    else for (const x of rows) io.out(`${x.rank}\t${x.id}\t${x.value}\n`);
    return 0;
  }
  const sorted = [...events].sort((a, b) => a.t - b.t || compareStr(a.id, b.id));
  if (json) io.out(formatJson(sorted.map((e) => ({ id: e.id, kind: e.kind, time: e.time }))));
  else for (const e of sorted) io.out(`${e.id}\t${e.time}\t${e.kind}\n`);
  return 0;
}

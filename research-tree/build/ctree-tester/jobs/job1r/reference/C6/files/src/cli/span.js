import { peakRate, rateOf } from '../agg/rate.js';
import { byCount, parseCountSpec } from '../filters/by-count.js';
import { formatJson } from '../format/json.js';
import { parseArgs } from './args.js';
import { loadEvents, usage } from './common.js';

function readSpec(text) {
  try {
    return parseCountSpec(text);
  } catch {
    return undefined;
  }
}

function duration(ms) {
  const parts = [];
  let rest = ms;
  for (const [unit, size] of [['d', 86400000], ['h', 3600000], ['m', 60000], ['s', 1000], ['ms', 1]]) {
    const n = Math.floor(rest / size);
    rest -= n * size;
    if (n > 0) parts.push(`${n}${unit}`);
  }
  return parts.length === 0 ? '0s' : parts.join(' ');
}

export function run(args, io) {
  const p = parseArgs(args, {
    flags: ['strict'],
    options: {
      count: readSpec,
      format: (v) => (v === 'text' || v === 'json' ? v : undefined),
      rate: (v) => (v === '' ? undefined : v),
      unit: (v) => (['day', 'hour', 'minute'].includes(v) ? v : undefined),
    },
  });
  if (p.error) return usage(io, 'span', p.error);
  if (p.opts.unit && !p.opts.rate) return usage(io, 'span', '--unit needs --rate');
  const r = loadEvents(io, p.files[0], p.opts.strict);
  if (r.message) return usage(io, 'span', r.message);
  if (r.code) return r.code;
  const events = p.opts.count ? byCount(r.events, p.opts.count) : r.events;
  const ts = events.map((e) => e.t);
  const first = events.length === 0 ? null : events.find((e) => e.t === Math.min(...ts)).time;
  const last = events.length === 0 ? null : events.find((e) => e.t === Math.max(...ts)).time;
  const spanMs = events.length === 0 ? 0 : Math.max(...ts) - Math.min(...ts);
  const name = p.opts.rate;
  const rate = name && !p.opts.unit ? rateOf(events, name).rate : undefined;
  const peak = name && p.opts.unit ? peakRate(events, name, p.opts.unit) : undefined;
  if (p.opts.format === 'json') {
    const out = { first, last, spanMs };
    if (rate !== undefined) out.rate = rate;
    if (peak !== undefined) out.peak = peak;
    io.out(formatJson(out));
    return 0;
  }
  io.out(`first: ${first ?? '-'}\nlast: ${last ?? '-'}\nspan: ${duration(spanMs)}\n`);
  if (rate !== undefined) io.out(`rate ${name}: ${rate}\n`);
  if (name && p.opts.unit) io.out(peak ? `peak ${name}: ${peak.key} ${peak.rate}\n` : `peak ${name}: -\n`);
  return 0;
}

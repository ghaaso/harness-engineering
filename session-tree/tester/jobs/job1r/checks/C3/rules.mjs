import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('C3', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/agg/rate.js');
  const mk = (id, time, counts = {}, ln = 1) => ev(id, time, 'k', counts, ln);
  const E = [
    mk('a', '2026-03-01T10:00:00Z', { n: 60 }, 1),
    mk('b', '2026-03-01T10:00:30Z', { n: 60 }, 2),
    mk('c', '2026-03-01T10:01:00Z', { n: 30 }, 3),
    mk('d', '2026-03-01T10:02:30Z', { n: 60, other: 5 }, 4),
  ];
  const K = (s) => `2026-03-01T${s}Z`;
  assertSorted(m.rateOf(E, 'n'), 'rate');
  assertSorted(m.ratesBy(E, 'n', 'minute'), 'rates');
  assertSorted(m.trend(E, 'n', 'minute'), 'trend');
  assertSorted(m.ewma(E, 'n', 'minute', 0.5), 'ewma');
  cliRules(ctx, 'rates', { base: ["--by","n"], bad: [["--by",""], ["--unit","week"], ["--sort","nope"], ["--limit","0"]] });
} });

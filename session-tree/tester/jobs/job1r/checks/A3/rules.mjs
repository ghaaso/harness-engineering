import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('A3', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/agg/per-bucket.js');
  const mk = (id, time, counts = {}, ln = 1) => ev(id, time, 'k', counts, ln);
  const E = [
    mk('a', '2026-03-01T10:00:10Z', { n: 2 }, 1),
    mk('b', '2026-03-01T10:00:50Z', { n: 3 }, 2),
    mk('c', '2026-03-01T10:02:05Z', { m: 4, n: 1 }, 3),
    mk('d', '2026-03-01T10:02:30Z', { n: 5 }, 4),
    mk('e', '2026-03-01T10:05:00Z', { m: 1, n: 0 }, 5),
    mk('f', '2026-03-01T11:00:00Z', { n: 7 }, 6),
    mk('g', '2026-03-02T09:30:00Z', { n: 4 }, 7),
  ];
  const K = (s) => `2026-${s}Z`;
  const bucket = (count, counts, key) => ({ count, counts, key });
  const MIN = [
    bucket(2, { n: 5 }, K('03-01T10:00:00')), bucket(2, { m: 4, n: 6 }, K('03-01T10:02:00')), bucket(1, { m: 1, n: 0 }, K('03-01T10:05:00')),
    bucket(1, { n: 7 }, K('03-01T11:00:00')), bucket(1, { n: 4 }, K('03-02T09:30:00')),
  ];
  assertSorted(m.perBucket(E, 'minute'), 'buckets');
  assertSorted(m.fillGaps(m.perBucket(E, 'minute'), 'minute'), 'filled');
  assertSorted(m.movingSum(m.perBucket(E, 'minute'), 2, 'n'), 'sums');
  assertSorted(m.peakWindow(m.perBucket(E, 'minute'), 2), 'window');
  cliRules(ctx, 'buckets', { base: [], bad: [["--unit","week"], ["--unit"], ["--sort","nope"], ["--limit","0"]] });
} });

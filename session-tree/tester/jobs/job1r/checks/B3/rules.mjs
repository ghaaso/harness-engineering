import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('B3', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/agg/top.js');
  const E = [
    ev('e1', '2026-03-01T10:00:00Z', 'deploy', { failed: 1, files: 12 }, 1),
    ev('e2', '2026-03-01T10:00:30Z', 'build', { cached: 5, targets: 8 }, 2),
    ev('e3', '2026-03-01T10:01:10Z', 'request', { calls: 40, errors: 2 }, 3),
    ev('e4', '2026-03-01T10:02:00Z', 'deploy', { files: 12 }, 4),
    ev('e5', '2026-03-01T10:02:00Z', 'build', { files: 12, targets: 3 }, 5),
    ev('e6', '2026-03-01T10:04:00Z', 'request', { calls: 1, files: 2 }, 6),
    ev('e0', '2026-03-01T10:00:00Z', 'deploy', { files: 12 }, 7),
  ];
  assertSorted(m.topBy(E, 'files'), 'top');
  assertSorted(m.topKinds(E), 'kinds');
  assertSorted(m.shares(E, 'files'), 'shares');
  assertSorted(m.histogram(E, 'files', 5), 'histogram');
  cliRules(ctx, 'ranking', { base: ["--by","files"], bad: [["--by",""], ["--top","0"], ["--sort","nope"], ["--limit","0"]] });
} });

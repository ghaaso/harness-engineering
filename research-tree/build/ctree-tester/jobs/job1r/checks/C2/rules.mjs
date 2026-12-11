import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('C2', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/filters/by-count.js');
  const E = [
  ev('e1', '2026-03-01T10:00:00Z', 'deploy', { failed: 1, files: 12 }, 1),
  ev('e2', '2026-03-01T10:00:30Z', 'build', { cached: 5, targets: 8 }, 2),
  ev('e3', '2026-03-01T10:01:10Z', 'request', { calls: 40, errors: 2 }, 3),
  ev('e4', '2026-03-01T10:02:00.500Z', 'deploy.canary', { files: 3 }, 4),
  ev('e5', '2026-03-01T10:03:00Z', 'build.cached', {}, 5),
  ev('e6', '2026-03-01T10:04:00Z', 'request', { calls: 1 }, 6),
];
  assertSorted(m.partitionByCount(E, { max: 12, min: 3, name: 'files' }), 'result');
  assertSorted(m.parseCountSpec('files:1..2'), 'spec');
  cliRules(ctx, 'select-count', { base: ["--spec","files:3..12"], bad: [["--spec","files"], ["--spec","files:5..3"], ["--sort","nope"], ["--limit","0"]] });
} });

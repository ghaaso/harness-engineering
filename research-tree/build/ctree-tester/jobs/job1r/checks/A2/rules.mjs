import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('A2', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/filters/by-kind.js');
  const E = [
  ev('e1', '2026-03-01T10:00:00Z', 'deploy', { failed: 1, files: 12 }, 1),
  ev('e2', '2026-03-01T10:00:30Z', 'build', { cached: 5, targets: 8 }, 2),
  ev('e3', '2026-03-01T10:01:10Z', 'request', { calls: 40, errors: 2 }, 3),
  ev('e4', '2026-03-01T10:02:00.500Z', 'deploy.canary', { files: 3 }, 4),
  ev('e5', '2026-03-01T10:03:00Z', 'build.cached', {}, 5),
  ev('e6', '2026-03-01T10:04:00Z', 'request', { calls: 1 }, 6),
];
  assertSorted(m.partitionByKind(E, { include: ['deploy*'], exclude: ['deploy.canary'] }), 'result');
  assertSorted(m.parseKindSpec('a*,!b'), 'spec');
  cliRules(ctx, 'select-kind', { base: ["--spec","deploy*,request"], bad: [["--spec","a,,b"], ["--spec","!"], ["--sort","nope"], ["--limit","0"]] });
} });

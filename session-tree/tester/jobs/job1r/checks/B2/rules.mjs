import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('B2', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/filters/by-window.js');
  const E = [
  ev('e1', '2026-03-01T10:00:00Z', 'deploy', { failed: 1, files: 12 }, 1),
  ev('e2', '2026-03-01T10:00:30Z', 'build', { cached: 5, targets: 8 }, 2),
  ev('e3', '2026-03-01T10:01:10Z', 'request', { calls: 40, errors: 2 }, 3),
  ev('e4', '2026-03-01T10:02:00.500Z', 'deploy.canary', { files: 3 }, 4),
  ev('e5', '2026-03-01T10:03:00Z', 'build.cached', {}, 5),
  ev('e6', '2026-03-01T10:04:00Z', 'request', { calls: 1 }, 6),
];
  assertSorted(m.partitionByWindow(E, { from: Date.parse('2026-03-01T10:00:30Z'), to: Date.parse('2026-03-01T10:03:00Z') }), 'result');
  assertSorted(m.parseWindowSpec('2026-03-01T10:00:30Z..'), 'spec');
  cliRules(ctx, 'select-window', { base: ["--spec","2026-03-01T10:00:30Z..2026-03-01T10:03:00Z"], bad: [["--spec","x"], ["--spec","2026-03-01T10:05:00Z..2026-03-01T10:00:00Z"], ["--sort","nope"], ["--limit","0"]] });
} });

import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('C5', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/validate/kinds.js');
  const E = [ev('e1', '2026-03-01T10:00:00Z', 'build', {}, 1), ev('e2', '2026-03-01T10:00:01Z', 'deploy', {}, 2), ev('e3', '2026-03-01T10:00:02Z', 'deploy.canary', {}, 3), ev('e4', '2026-03-01T10:00:03Z', 'bulid', {}, 4), ev('e5', '2026-03-01T10:00:04Z', 'request', {}, 5), ev('e6', '2026-03-01T10:00:05Z', 'Request', {}, 6), ev('e7', '2026-03-01T10:00:06Z', 'zzz', {}, 7)];
  assertSorted(m.checkKinds(E), 'problems');
  assertSorted(m.kindReport(E), 'report');
  cliRules(ctx, 'kind-report', { base: [], bad: [["--allowed","a,,b"], ["--allowed",""], ["--sort","nope"], ["--limit","0"]] });
} });

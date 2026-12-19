import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('A5', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/validate/duplicates.js');
  const E = [ev('a', '2026-03-01T10:00:00Z', 'k', {}, 1), ev('b', '2026-03-01T10:00:01Z', 'k', {}, 2), ev('a', '2026-03-01T10:00:02Z', 'k', {}, 3), ev('c', '2026-03-01T10:00:03Z', 'k', {}, 5), ev('a', '2026-03-01T10:00:04Z', 'k', {}, 6), ev('b', '2026-03-01T10:00:05Z', 'k', {}, 7)];
  const lines = (l) => l.map((e) => e.line).join(',');
  assertSorted(m.checkDuplicates(E), 'problems');
  assertSorted(m.duplicateGroups(E), 'groups');
  assertSorted(m.dedupe(E, 'last'), 'events');
  cliRules(ctx, 'duplicates', { base: [], bad: [["--min","1"], ["--min","x"], ["--sort","nope"], ["--limit","0"]] });
} });

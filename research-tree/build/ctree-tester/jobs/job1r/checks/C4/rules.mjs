import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('C4', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/format/logfmt.js');
  const out = [m.formatLogfmt({ count: 1, first: 'a', kinds: { k: { count: 1, counts: { n: 2 } } }, last: 'a', totals: { n: 2 } }), m.formatLogfmtEvents([]), m.formatLogfmtProblems([])];
  for (const s of out) if (typeof s !== 'string') throw new Error('not text');
  cliRules(ctx, 'summary', { bad: [['--format', 'logfmtx']] });
  cliRules(ctx, 'export-logfmt', { bad: [['--what', 'xml'], ['--only', '']] });
} });

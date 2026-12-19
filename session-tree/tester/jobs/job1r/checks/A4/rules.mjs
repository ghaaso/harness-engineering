import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('A4', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/format/csv.js');
  const out = [m.formatCsv({ count: 1, first: 'a', kinds: { k: { count: 1, counts: { n: 2 } } }, last: 'a', totals: { n: 2 } }), m.formatCsvEvents([]), m.formatCsvProblems([])];
  for (const s of out) if (typeof s !== 'string') throw new Error('not text');
  cliRules(ctx, 'summary', { bad: [['--format', 'csvx']] });
  cliRules(ctx, 'export-csv', { bad: [['--what', 'xml'], ['--only', '']] });
} });

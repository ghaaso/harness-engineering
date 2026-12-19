import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('B4', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/format/markdown.js');
  const out = [m.formatMarkdown({ count: 1, first: 'a', kinds: { k: { count: 1, counts: { n: 2 } } }, last: 'a', totals: { n: 2 } }), m.formatMarkdownEvents([]), m.formatMarkdownProblems([])];
  for (const s of out) if (typeof s !== 'string') throw new Error('not text');
  cliRules(ctx, 'summary', { bad: [['--format', 'markdownx']] });
  cliRules(ctx, 'export-markdown', { bad: [['--what', 'xml'], ['--only', '']] });
} });

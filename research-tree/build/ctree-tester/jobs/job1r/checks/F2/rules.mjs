import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('F2', { oldCommit: true, dynamic: async (ctx) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  const { summarize } = await ctx.imp('src/summary.js');
  const { parseArgs } = await ctx.imp('src/cli/args.js');
  assertSorted(summarize(parseLog(`${messy}{"id":"z","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"b":1,"a":2}}\n`).events), 'summary');
  assertSorted(parseArgs(['--strict', 'f'], { flags: ['strict'] }), 'args');
  cliRules(ctx, 'summary', { json: true });
  cliRules(ctx, 'errors', { base: [], bad: [["--code","nope"], ["--code"], ["--sort","nope"], ["--limit","0"]] });
} });

import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('F1', { oldCommit: true, dynamic: async (ctx) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  for (const g of garbage) for (const e of parseLog(g).errors) if (!CODES.includes(e.code)) throw new Error(`error code ${e.code}`);
  assertSorted(parseLog(`${messy}{"id":"z","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"b":1,"a":2}}\n`), 'result');
} });

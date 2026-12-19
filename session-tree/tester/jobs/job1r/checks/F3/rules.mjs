import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('F3', { oldCommit: false, dynamic: async (ctx) => {
  cliRules(ctx, 'summary', { json: true, bad: [['--format', 'xml'], ['--format'], ['--only', '']] });
  cliRules(ctx, 'check', { bad: [['--validators', 'no-such']] });
  cliRules(ctx, 'counts', { base: [], bad: [["--min","x"], ["--only","a,,b"], ["--sort","nope"], ["--limit","0"]] });
} });

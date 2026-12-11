import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('C6', { oldCommit: false, dynamic: async (ctx) => {
  cliRules(ctx, 'span', { json: false, bad: [['--unit', 'hour'], ['--rate']] });
  cliRules(ctx, 'smooth', { base: ["--by","n","--alpha","0.5"], bad: [["--alpha","0"], ["--alpha","1.5"], ["--sort","nope"], ["--limit","0"]] });
} });

import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('A6', { oldCommit: false, dynamic: async (ctx) => {
  cliRules(ctx, 'kinds', { bad: [['--min', '0'], ['--min', 'x'], ['--min']] });
  cliRules(ctx, 'windows', { base: ["--size","2"], bad: [["--size","0"], ["--unit","week"], ["--sort","nope"], ["--limit","0"]] });
} });

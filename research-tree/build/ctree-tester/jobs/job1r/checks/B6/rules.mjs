import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('B6', { oldCommit: false, dynamic: async (ctx) => {
  cliRules(ctx, 'ids', { bad: [['--top', '0', '--by', 'x'], ['--kind'], ['--window', 'x']] });
  cliRules(ctx, 'histogram', { base: ["--by","files","--width","10"], bad: [["--width","0"], ["--by",""], ["--sort","nope"], ["--limit","0"]] });
} });

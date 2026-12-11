import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('B6', { oldCommit: false, dynamic: async (ctx) => cliRules(ctx, 'ids', { bad: [['--limit', '0'], ['--limit', 'x'], ['--kind']] }) });

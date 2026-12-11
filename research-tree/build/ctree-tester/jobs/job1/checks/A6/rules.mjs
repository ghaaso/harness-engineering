import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('A6', { oldCommit: false, dynamic: async (ctx) => cliRules(ctx, 'kinds', { bad: [['--min', '0'], ['--min', 'x'], ['--min']] }) });

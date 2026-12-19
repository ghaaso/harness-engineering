import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('C6', { oldCommit: false, dynamic: async (ctx) => cliRules(ctx, 'span', { json: true }) });

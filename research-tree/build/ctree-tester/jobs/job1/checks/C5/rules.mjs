import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('C5', { oldCommit: false, dynamic: async (ctx) => {
  const { checkKinds } = await ctx.imp('src/validate/kinds.js');
  const r = checkKinds([ev('a', '2026-03-01T10:00:00Z', 'x', { b: 1 }, 1), ev('b', '2026-03-01T10:00:05Z', 'y', { a: 2, n: 3 }, 2), ev('a', '2026-03-01T10:00:02Z', 'x', { n: 1 }, 3)], ['x']);
  if (r.length !== 1) throw new Error('expected one problem');
  assertSorted(r, 'result');
} });

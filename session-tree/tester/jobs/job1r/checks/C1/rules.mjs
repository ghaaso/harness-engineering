import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('C1', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/kinds/request.js');
  for (const g of [...garbage, messy, `${line('a', '2026-03-01T10:00:00Z', 'request', { calls: 3, errors: 1 })}\n`]) {
    const r = m.readRequests(g);
    assertSorted(r, 'result');
    for (const e of r.errors) if (!CODES.includes(e.code)) throw new Error(`error code ${e.code}`);
    assertSorted(m.summarizeRequests(r.records), 'summary');
    assertSorted(m.groupRequests(r.records, 'day'), 'groups');
  }
  cliRules(ctx, 'requests', { base: [], bad: [["--min-rate","2"], ["--min-rate","x"], ["--sort","nope"], ["--limit","0"]] });
} });

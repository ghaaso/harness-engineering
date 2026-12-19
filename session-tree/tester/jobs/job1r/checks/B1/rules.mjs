import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('B1', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/kinds/build.js');
  for (const g of [...garbage, messy, `${line('a', '2026-03-01T10:00:00Z', 'build', { targets: 3, cached: 1 })}\n`]) {
    const r = m.readBuilds(g);
    assertSorted(r, 'result');
    for (const e of r.errors) if (!CODES.includes(e.code)) throw new Error(`error code ${e.code}`);
    assertSorted(m.summarizeBuilds(r.records), 'summary');
    assertSorted(m.groupBuilds(r.records, 'day'), 'groups');
  }
  cliRules(ctx, 'builds', { base: [], bad: [["--min-rate","2"], ["--min-rate","x"], ["--sort","nope"], ["--limit","0"]] });
} });

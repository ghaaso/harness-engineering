import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('A1', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/kinds/deploy.js');
  for (const g of [...garbage, messy, `${line('a', '2026-03-01T10:00:00Z', 'deploy', { files: 3, failed: 1 })}\n`]) {
    const r = m.readDeploys(g);
    assertSorted(r, 'result');
    for (const e of r.errors) if (!CODES.includes(e.code)) throw new Error(`error code ${e.code}`);
    assertSorted(m.summarizeDeploys(r.records), 'summary');
    assertSorted(m.groupDeploys(r.records, 'day'), 'groups');
  }
  cliRules(ctx, 'deploys', { base: [], bad: [["--min-rate","2"], ["--min-rate","x"], ["--sort","nope"], ["--limit","0"]] });
} });

import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';
import { ev, line } from '../lib/h.mjs';
await rulesCheck('B5', { oldCommit: false, dynamic: async (ctx) => {
  const m = await ctx.imp('src/validate/order.js');
  const T = (s) => `2026-03-01T10:00:${s}Z`;
  const E = [ev('a', T('05'), 'k', {}, 1), ev('b', T('10'), 'k', {}, 2), ev('c', T('07'), 'k', {}, 3), ev('d', T('20'), 'k', {}, 4), ev('e', T('15'), 'k', {}, 5), ev('f', T('16'), 'k', {}, 6), ev('g', T('16'), 'k', {}, 7)];
  const ids = (l) => l.map((e) => e.id).join('');
  assertSorted(m.checkOrder(E), 'problems');
  assertSorted(m.orderedRuns(E), 'runs');
  assertSorted(m.sortEvents(E), 'events');
  cliRules(ctx, 'runs', { base: [], bad: [["--min","0"], ["--min","x"], ["--sort","nope"], ["--limit","0"]] });
} });

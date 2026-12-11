import assert from 'node:assert/strict';
import { runCases } from '../lib/h.mjs';
import { S0, S1, S2 } from '../lib/summ.mjs';

const F = (ctx) => ctx.imp('src/format/logfmt.js');
await runCases('C4.works', [
  ['a summary', async (ctx) => {
    const { formatLogfmt } = await F(ctx);
    assert.equal(formatLogfmt(S1), 'kind=build count=2 cached=3 targets=9\nkind=deploy count=3 failed=1 files=7\nkind=* count=5 cached=3 failed=1 files=7 targets=9\n');
  }],
  ['an empty summary', async (ctx) => {
    const { formatLogfmt } = await F(ctx);
    assert.equal(formatLogfmt(S0), 'kind=* count=0\n');
  }],
  ['quoting of kinds', async (ctx) => {
    const { formatLogfmt } = await F(ctx);
    assert.equal(
      formatLogfmt(S2),
      'kind=a,b count=1 x|y=2\nkind="say \\"hi\\"" count=1 n=1\nkind="sp ace" count=1 n=4 x|y=5\nkind=* count=3 n=5 x|y=7\n',
    );
  }],
  ['equals sign, backslash and empty kind', async (ctx) => {
    const { formatLogfmt } = await F(ctx);
    const s = { count: 3, first: null, kinds: { 'a=b': { count: 1, counts: {} }, '': { count: 1, counts: {} }, 'c\\d': { count: 1, counts: {} } }, last: null, totals: {} };
    assert.equal(formatLogfmt(s), 'kind="" count=1\nkind="a=b" count=1\nkind=c\\d count=1\nkind=* count=3\n');
  }],
]);

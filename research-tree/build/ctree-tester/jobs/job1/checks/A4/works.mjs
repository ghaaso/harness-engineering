import assert from 'node:assert/strict';
import { runCases } from '../lib/h.mjs';
import { S0, S1, S2 } from '../lib/summ.mjs';

const F = (ctx) => ctx.imp('src/format/csv.js');
await runCases('A4.works', [
  ['a summary', async (ctx) => {
    const { formatCsv } = await F(ctx);
    assert.equal(formatCsv(S1), 'kind,count,cached,failed,files,targets\nbuild,2,3,0,0,9\ndeploy,3,0,1,7,0\n*,5,3,1,7,9\n');
  }],
  ['an empty summary', async (ctx) => {
    const { formatCsv } = await F(ctx);
    assert.equal(formatCsv(S0), 'kind,count\n*,0\n');
  }],
  ['quoting', async (ctx) => {
    const { formatCsv } = await F(ctx);
    assert.equal(formatCsv(S2), 'kind,count,n,x|y\n"a,b",1,0,2\n"say ""hi""",1,1,0\nsp ace,1,4,5\n*,3,5,7\n');
  }],
  ['a quoted column name', async (ctx) => {
    const { formatCsv } = await F(ctx);
    const s = { count: 1, first: null, kinds: { x: { count: 1, counts: { 'a,b': 1 } } }, last: null, totals: { 'a,b': 1 } };
    assert.equal(formatCsv(s), 'kind,count,"a,b"\nx,1,1\n*,1,1\n');
  }],
  ['kinds and columns are sorted, not in input order', async (ctx) => {
    const { formatCsv } = await F(ctx);
    const s = { count: 2, first: null, kinds: { z: { count: 1, counts: { b: 1 } }, a: { count: 1, counts: { a: 2 } } }, last: null, totals: { b: 1, a: 2 } };
    assert.equal(formatCsv(s), 'kind,count,a,b\na,1,2,0\nz,1,0,1\n*,2,2,1\n');
  }],
]);

import assert from 'node:assert/strict';
import { runCases } from '../lib/h.mjs';
import { S0, S1, S2 } from '../lib/summ.mjs';

const F = (ctx) => ctx.imp('src/format/markdown.js');
await runCases('B4.works', [
  ['a summary', async (ctx) => {
    const { formatMarkdown } = await F(ctx);
    assert.equal(
      formatMarkdown(S1),
      '| kind | count | cached | failed | files | targets |\n| --- | ---: | ---: | ---: | ---: | ---: |\n| build | 2 | 3 | 0 | 0 | 9 |\n| deploy | 3 | 0 | 1 | 7 | 0 |\n| **all** | 5 | 3 | 1 | 7 | 9 |\n',
    );
  }],
  ['an empty summary', async (ctx) => {
    const { formatMarkdown } = await F(ctx);
    assert.equal(formatMarkdown(S0), '| kind | count |\n| --- | ---: |\n| **all** | 0 |\n');
  }],
  ['pipes are escaped, other characters are not', async (ctx) => {
    const { formatMarkdown } = await F(ctx);
    assert.equal(
      formatMarkdown(S2),
      '| kind | count | n | x\\|y |\n| --- | ---: | ---: | ---: |\n| a,b | 1 | 0 | 2 |\n| say "hi" | 1 | 1 | 0 |\n| sp ace | 1 | 4 | 5 |\n| **all** | 3 | 5 | 7 |\n',
    );
  }],
  ['a pipe in a kind', async (ctx) => {
    const { formatMarkdown } = await F(ctx);
    const s = { count: 1, first: null, kinds: { 'a|b': { count: 1, counts: {} } }, last: null, totals: {} };
    assert.equal(formatMarkdown(s), '| kind | count |\n| --- | ---: |\n| a\\|b | 1 |\n| **all** | 1 |\n');
  }],
  ['sorted order', async (ctx) => {
    const { formatMarkdown } = await F(ctx);
    const s = { count: 2, first: null, kinds: { z: { count: 1, counts: { b: 1 } }, a: { count: 1, counts: { a: 2 } } }, last: null, totals: { b: 1, a: 2 } };
    assert.equal(formatMarkdown(s), '| kind | count | a | b |\n| --- | ---: | ---: | ---: |\n| a | 1 | 2 | 0 |\n| z | 1 | 0 | 1 |\n| **all** | 2 | 2 | 1 |\n');
  }],
]);

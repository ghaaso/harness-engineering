import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';

const T = '2026-03-01T10:00:00Z';
const V = (ctx) => ctx.imp('src/validate/duplicates.js');
await runCases('A5.works', [
  ['no events, no duplicates', async (ctx) => {
    const { checkDuplicates } = await V(ctx);
    assert.deepEqual(checkDuplicates([]), []);
    assert.deepEqual(checkDuplicates([ev('a', T, 'x', {}, 1), ev('b', T, 'x', {}, 2)]), []);
  }],
  ['every repeat is a problem, the first is not', async (ctx) => {
    const { checkDuplicates } = await V(ctx);
    const r = checkDuplicates([ev('a', T, 'x', {}, 1), ev('b', T, 'x', {}, 2), ev('a', T, 'x', {}, 3), ev('a', T, 'y', {}, 5), ev('b', T, 'x', {}, 8)]);
    assert.deepEqual(r, [
      { code: 'duplicate-id', id: 'a', line: 3 },
      { code: 'duplicate-id', id: 'a', line: 5 },
      { code: 'duplicate-id', id: 'b', line: 8 },
    ]);
  }],
  ['ids are compared exactly', async (ctx) => {
    const { checkDuplicates } = await V(ctx);
    assert.deepEqual(checkDuplicates([ev('a', T, 'x', {}, 1), ev('A', T, 'x', {}, 2), ev('a ', T, 'x', {}, 3)]), []);
  }],
  ['the input is not changed', async (ctx) => {
    const { checkDuplicates } = await V(ctx);
    const l = [ev('a', T, 'x', {}, 1), ev('a', T, 'x', {}, 2)];
    const copy = JSON.stringify(l);
    checkDuplicates(l);
    assert.equal(JSON.stringify(l), copy);
  }],
]);

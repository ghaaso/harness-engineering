import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';

const T = '2026-03-01T10:00:00Z';
const V = (ctx) => ctx.imp('src/validate/kinds.js');
await runCases('C5.works', [
  ['all kinds allowed', async (ctx) => {
    const { checkKinds } = await V(ctx);
    assert.deepEqual(checkKinds([], ['x']), []);
    assert.deepEqual(checkKinds([ev('a', T, 'x', {}, 1), ev('b', T, 'y', {}, 2)], ['x', 'y']), []);
  }],
  ['a kind not in the list is a problem, in input order', async (ctx) => {
    const { checkKinds } = await V(ctx);
    const r = checkKinds([ev('a', T, 'x', {}, 1), ev('b', T, 'q', {}, 2), ev('c', T, 'x', {}, 3), ev('d', T, 'r', {}, 7)], ['x']);
    assert.deepEqual(r, [{ code: 'unknown-kind', id: 'b', line: 2 }, { code: 'unknown-kind', id: 'd', line: 7 }]);
  }],
  ['kinds are compared exactly, with no patterns', async (ctx) => {
    const { checkKinds } = await V(ctx);
    const r = checkKinds([ev('a', T, 'deploy.web', {}, 1), ev('b', T, 'Deploy', {}, 2)], ['deploy.*', 'deploy']);
    assert.equal(r.length, 2);
  }],
  ['an empty list allows nothing', async (ctx) => {
    const { checkKinds } = await V(ctx);
    assert.equal(checkKinds([ev('a', T, 'x', {}, 1)], []).length, 1);
  }],
  ['allowed must be an array', async (ctx) => {
    const { checkKinds } = await V(ctx);
    for (const a of [undefined, 'x', null, { x: 1 }]) assert.throws(() => checkKinds([], a), TypeError);
  }],
]);

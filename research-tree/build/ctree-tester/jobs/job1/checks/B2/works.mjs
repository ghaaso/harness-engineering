import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';

const events = [ev('1', '2026-03-01T10:00:00Z', 'x'), ev('2', '2026-03-01T10:00:00.500Z', 'x'), ev('3', '2026-03-01T10:00:10Z', 'x'), ev('4', '2026-03-01T10:05:00Z', 'x')];
const ids = (l) => l.map((e) => e.id).join('');
const W = (ctx) => ctx.imp('src/filters/by-window.js');
await runCases('B2.works', [
  ['no bounds keeps everything', async (ctx) => {
    const { filterByWindow } = await W(ctx);
    assert.equal(ids(filterByWindow(events)), '1234');
    assert.equal(ids(filterByWindow(events, {})), '1234');
  }],
  ['from is inclusive', async (ctx) => {
    const { filterByWindow } = await W(ctx);
    assert.equal(ids(filterByWindow(events, { from: '2026-03-01T10:00:10Z' })), '34');
    assert.equal(ids(filterByWindow(events, { from: '2026-03-01T10:00:00Z' })), '1234');
  }],
  ['to is exclusive', async (ctx) => {
    const { filterByWindow } = await W(ctx);
    assert.equal(ids(filterByWindow(events, { to: '2026-03-01T10:00:10Z' })), '12');
    assert.equal(ids(filterByWindow(events, { to: '2026-03-01T10:00:00Z' })), '');
  }],
  ['both bounds, with milliseconds', async (ctx) => {
    const { filterByWindow } = await W(ctx);
    assert.equal(ids(filterByWindow(events, { from: '2026-03-01T10:00:00.250Z', to: '2026-03-01T10:00:10.1Z' })), '23');
  }],
  ['a bad bound throws RangeError', async (ctx) => {
    const { filterByWindow } = await W(ctx);
    for (const b of [{ from: 'soon' }, { to: '2026-03-01' }, { from: 5 }, { to: '2026-02-30T00:00:00Z' }, { from: null }]) {
      assert.throws(() => filterByWindow(events, b), RangeError, JSON.stringify(b));
    }
  }],
  ['order kept, input not changed', async (ctx) => {
    const { filterByWindow } = await W(ctx);
    const copy = [...events];
    const out = filterByWindow([events[3], events[0]], { from: '2026-03-01T10:00:00Z' });
    assert.equal(ids(out), '41');
    assert.deepEqual(events, copy);
  }],
]);

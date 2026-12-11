import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';

const P = (ctx) => ctx.imp('src/agg/per-minute.js');
await runCases('A3.works', [
  ['empty input', async (ctx) => {
    const { perMinute } = await P(ctx);
    assert.deepEqual(perMinute([]), {});
  }],
  ['buckets by utc minute with counts summed', async (ctx) => {
    const { perMinute } = await P(ctx);
    const r = perMinute([
      ev('a', '2026-03-01T10:00:05Z', 'x', { n: 1, m: 2 }),
      ev('b', '2026-03-01T10:00:59.999Z', 'y', { n: 2 }),
      ev('c', '2026-03-01T10:01:00Z', 'x', { n: 4 }),
    ]);
    assert.deepEqual(r, {
      '2026-03-01T10:00': { count: 2, counts: { m: 2, n: 3 } },
      '2026-03-01T10:01': { count: 1, counts: { n: 4 } },
    });
  }],
  ['keys come out in time order whatever the input order', async (ctx) => {
    const { perMinute } = await P(ctx);
    const r = perMinute([ev('a', '2026-03-02T00:00:00Z', 'x'), ev('b', '2026-03-01T23:59:59Z', 'x'), ev('c', '2026-03-01T09:30:00Z', 'x')]);
    assert.deepEqual(Object.keys(r), ['2026-03-01T09:30', '2026-03-01T23:59', '2026-03-02T00:00']);
  }],
  ['minutes without events are not listed; an event without counts has empty counts', async (ctx) => {
    const { perMinute } = await P(ctx);
    const r = perMinute([ev('a', '2026-03-01T10:00:00Z', 'x'), ev('b', '2026-03-01T10:09:00Z', 'x')]);
    assert.deepEqual(r, { '2026-03-01T10:00': { count: 1, counts: {} }, '2026-03-01T10:09': { count: 1, counts: {} } });
  }],
]);

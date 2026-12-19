import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';

const K = 'request';
const L = (id, time, counts) => line(id, time, K, counts);
const mk = (id, time, req, opt, extra = 0) => {
  const rate = Math.round((opt / req) * 1000) / 1000;
  const t = Date.parse(time);
  return { calls: req, errors: opt, id, ok: req - opt, rate, retries: extra, t, time };
};
const C = (req, opt, extra) => {
  const c = { calls: req };
  if (opt !== undefined) c.errors = opt;
  if (extra !== undefined) c.retries = extra;
  return c;
};
await runCases('C1.works', [
  ['a record with derived numbers', async (ctx) => {
    const m = await ctx.imp('src/kinds/request.js');
    const r = m.readRequests(log(L('a', '2026-03-01T10:00:00Z', C(4, 1, 2))));
    assert.deepEqual(r.errors, []);
    assert.deepEqual(r.records, [mk('a', '2026-03-01T10:00:00Z', 4, 1, 2)]);
  }],
  ['the optional count defaults to zero', async (ctx) => {
    const m = await ctx.imp('src/kinds/request.js');
    const r = m.readRequests(log(L('a', '2026-03-01T10:00:00Z', C(5))));
    assert.deepEqual(r.records, [mk('a', '2026-03-01T10:00:00Z', 5, 0)]);
  }],
  ['the rate is rounded to three places', async (ctx) => {
    const m = await ctx.imp('src/kinds/request.js');
    const r = m.readRequests(log(L('a', '2026-03-01T10:00:00Z', C(3, 1)), L('b', '2026-03-01T10:00:01Z', C(3, 2))));
    assert.deepEqual(r.records.map((x) => x.rate), [0.333, 0.667]);
  }],
  ['other kinds are skipped without error', async (ctx) => {
    const m = await ctx.imp('src/kinds/request.js');
    const r = m.readRequests(log(line('z', '2026-03-01T10:00:00Z', 'other', { calls: 0 }), L('a', '2026-03-01T10:00:01Z', C(2, 0))));
    assert.deepEqual(r.errors, []);
    assert.deepEqual(r.records.map((x) => x.id), ['a']);
  }],
  ['bad counts are errors on the right line', async (ctx) => {
    const m = await ctx.imp('src/kinds/request.js');
    const r = m.readRequests(log(L('a', '2026-03-01T10:00:00Z', C(2, 3)), L('b', '2026-03-01T10:00:01Z', { other: 1 }), L('c', '2026-03-01T10:00:02Z', C(0, 0)), L('d', '2026-03-01T10:00:03Z', C(2, 1))));
    assert.deepEqual(r.errors, [{ code: 'bad-counts', line: 1 }, { code: 'bad-counts', line: 2 }, { code: 'bad-counts', line: 3 }]);
    assert.deepEqual(r.records.map((x) => x.id), ['d']);
  }],
  ['parse errors are carried and everything is sorted', async (ctx) => {
    const m = await ctx.imp('src/kinds/request.js');
    const r = m.readRequests(log(L('b', '2026-03-01T10:00:05Z', C(2, 1)), 'garbage', L('a', '2026-03-01T10:00:05Z', C(2, 1)), L('c', '2026-03-01T10:00:01Z', C(9, 3)), L('e', '2026-03-01T10:00:00Z', C(1, 2)), '{"id":"q"}'));
    assert.deepEqual(r.errors, [{ code: 'bad-json', line: 2 }, { code: 'bad-counts', line: 5 }, { code: 'missing-field', line: 6 }]);
    assert.deepEqual(r.records.map((x) => x.id), ['c', 'a', 'b']);
  }],
  ['describe', async (ctx) => {
    const m = await ctx.imp('src/kinds/request.js');
    const r = m.readRequests(log(L('a', '2026-03-01T10:00:00Z', C(3, 1))));
    assert.equal(m.describeRequest(r.records[0]), 'a: 2/3 ok, 33.3% errors');
  }],
  ['retries are carried', async (ctx) => {
    const m = await ctx.imp('src/kinds/request.js');
    const r = m.readRequests(log(L('a', '2026-03-01T10:00:00Z', C(3, 1, 7))));
    assert.equal(r.records[0].retries, 7);
  }],
]);

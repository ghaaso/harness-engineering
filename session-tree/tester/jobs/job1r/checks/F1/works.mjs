import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';

const E = (id, time, kind, counts, ln) => ({ counts, id, kind, line: ln, t: Date.parse(time), time });
const T = '2026-03-01T10:00:00Z';
await runCases('F1.works', [
  ['a good line becomes an event, counts sorted, fields dropped', async (ctx) => {
    const { parseLog } = await ctx.imp('src/parse.js');
    const r = parseLog(`{"id":"a","time":"${T}","kind":"x","counts":{"b":1,"a":2},"extra":9}\n`);
    assert.deepEqual(r.errors, []);
    assert.deepEqual(r.events, [E('a', T, 'x', { a: 2, b: 1 }, 1)]);
    assert.deepEqual(Object.keys(r.events[0].counts), ['a', 'b']);
    assert.deepEqual(parseLog(log(line('n', T, 'x'))).events[0].counts, {});
  }],
  ['blank lines, CRLF and physical line numbers', async (ctx) => {
    const { parseLog } = await ctx.imp('src/parse.js');
    const r = parseLog(`\n  \n${line('a', T, 'x', { n: 1 })}\r\n\r\n${line('b', '2026-03-01T10:00:01.5Z', 'y', {})}`);
    assert.deepEqual(r.errors, []);
    assert.deepEqual(r.events.map((e) => [e.id, e.line]), [['a', 3], ['b', 5]]);
    assert.equal(r.events[1].t, Date.parse('2026-03-01T10:00:01.500Z'));
  }],
  ['error codes in order of priority', async (ctx) => {
    const { parseLog } = await ctx.imp('src/parse.js');
    const r = parseLog([
      'nope', '[1]', 'null', '{"id":"a","time":"' + T + '"}', '{"id":"","time":"' + T + '","kind":"k"}', '{"id":"a","time":5,"kind":"k"}',
      '{"id":"a","time":"2026-02-30T10:00:00Z","kind":"k"}', '{"id":"a","time":"2026-03-01 10:00:00","kind":"k"}',
      '{"id":"a","time":"' + T + '","kind":"k","counts":[1]}', '{"id":"a","time":"' + T + '","kind":"k","counts":{"n":1.5}}',
      '{"id":"a","time":"' + T + '","kind":"k","counts":{"n":"1"}}', '{"id":"a","time":"' + T + '","kind":"k","counts":null}',
    ].join('\n'));
    assert.deepEqual(r.errors.map((e) => e.code), ['bad-json', 'bad-json', 'bad-json', 'missing-field', 'missing-field', 'missing-field', 'bad-time', 'bad-time', 'bad-counts', 'bad-counts', 'bad-counts', 'bad-counts']);
    assert.deepEqual(r.errors.map((e) => e.line), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
    assert.deepEqual(r.events, []);
  }],
  ['parseLog never throws', async (ctx) => {
    const { parseLog } = await ctx.imp('src/parse.js');
    for (const v of [undefined, null, 5, {}, '', '\u0000']) assert.doesNotThrow(() => parseLog(v));
    assert.deepEqual(parseLog(''), { errors: [], events: [] });
  }],
  ['parseTime', async (ctx) => {
    const { parseTime } = await ctx.imp('src/time.js');
    assert.equal(parseTime('2026-03-01T10:00:00Z'), Date.UTC(2026, 2, 1, 10));
    assert.equal(parseTime('2026-03-01T10:00:00.5Z'), Date.UTC(2026, 2, 1, 10, 0, 0, 500));
    assert.equal(parseTime('2026-03-01T10:00:00.12Z'), Date.UTC(2026, 2, 1, 10, 0, 0, 120));
    assert.equal(parseTime('2024-02-29T00:00:00Z'), Date.UTC(2024, 1, 29));
    for (const bad of ['2026-02-30T00:00:00Z', '2025-02-29T00:00:00Z', '2026-03-01T24:00:00Z', '2026-03-01T10:60:00Z', '2026-03-01T10:00:60Z', '2026-03-01T10:00:00', '2026-03-01T10:00:00+00:00', '2026-03-01T10:00:00.1234Z', '2026-3-1T10:00:00Z', '', 'yesterday', ' 2026-03-01T10:00:00Z']) assert.equal(parseTime(bad), null, bad);
    assert.equal(parseTime(undefined), null);
  }],
  ['formatTime', async (ctx) => {
    const { formatTime, parseTime } = await ctx.imp('src/time.js');
    assert.equal(formatTime(Date.UTC(2026, 2, 1, 10)), '2026-03-01T10:00:00Z');
    assert.equal(formatTime(Date.UTC(2026, 2, 1, 10, 0, 0, 500)), '2026-03-01T10:00:00.500Z');
    assert.equal(formatTime(Date.UTC(2026, 2, 1, 10, 0, 0, 5)), '2026-03-01T10:00:00.005Z');
    assert.equal(formatTime(0), '1970-01-01T00:00:00Z');
    assert.equal(parseTime(formatTime(1772359200123)), 1772359200123);
    assert.throws(() => formatTime(1.5), TypeError);
    assert.throws(() => formatTime('5'), TypeError);
    assert.throws(() => formatTime(NaN), TypeError);
    assert.throws(() => formatTime(Date.UTC(10000, 0, 1)), RangeError);
    assert.throws(() => formatTime(9e15), RangeError);
  }],
  ['floorTo', async (ctx) => {
    const { floorTo } = await ctx.imp('src/time.js');
    const t = Date.UTC(2026, 2, 1, 10, 7, 9, 321);
    assert.equal(floorTo(t, 'minute'), Date.UTC(2026, 2, 1, 10, 7));
    assert.equal(floorTo(t, 'hour'), Date.UTC(2026, 2, 1, 10));
    assert.equal(floorTo(t, 'day'), Date.UTC(2026, 2, 1));
    assert.equal(floorTo(Date.UTC(2026, 2, 1, 10), 'hour'), Date.UTC(2026, 2, 1, 10));
    for (const u of ['week', '', 'minutes', 'toString', undefined]) assert.throws(() => floorTo(t, u), RangeError, String(u));
  }],
  ['parseDuration', async (ctx) => {
    const { parseDuration } = await ctx.imp('src/time.js');
    assert.equal(parseDuration('90s'), 90000);
    assert.equal(parseDuration('1h30m'), 5400000);
    assert.equal(parseDuration('2d'), 172800000);
    assert.equal(parseDuration('250ms'), 250);
    assert.equal(parseDuration('1m30s250ms'), 90250);
    assert.equal(parseDuration('1d2h3m4s5ms'), 93784005);
    assert.equal(parseDuration('0s'), 0);
    for (const bad of ['', 'h', '5', '1h1h', '30m1h', '1 h', '-5s', '1.5h', '5x', '1s1d', 'ms', '5m ', undefined, 5]) assert.equal(parseDuration(bad), null, String(bad));
  }],
  ['compareStr and sortedObject', async (ctx) => {
    const { compareStr, sortedObject } = await ctx.imp('src/util.js');
    assert.equal(compareStr('a', 'b'), -1);
    assert.equal(compareStr('b', 'a'), 1);
    assert.equal(compareStr('a', 'a'), 0);
    assert.equal(compareStr('B', 'a'), -1);
    assert.equal(compareStr('a', 'ab'), -1);
    const o = sortedObject({ b: 1, B: 2, a: 3, ab: 4, a_: 5 });
    assert.deepEqual(Object.keys(o), ['B', 'a', 'a_', 'ab', 'b']);
    assert.equal(o.B, 2);
  }],
  ['round', async (ctx) => {
    const { round } = await ctx.imp('src/util.js');
    assert.equal(round(1.2345, 2), 1.23);
    assert.equal(round(2.5, 0), 3);
    assert.equal(round(0.3333333, 3), 0.333);
    assert.equal(round(5, 3), 5);
    assert.equal(round(0.6667, 3), 0.667);
    assert.throws(() => round(NaN, 2), TypeError);
    assert.throws(() => round(Infinity, 2), TypeError);
    assert.throws(() => round('1', 2), TypeError);
    for (const d of [-1, 10, 1.5, '2', undefined]) assert.throws(() => round(1, d), RangeError, String(d));
  }],
  ['stats: sum, mean, median', async (ctx) => {
    const m = await ctx.imp('src/stats.js');
    assert.equal(m.sum([]), 0);
    assert.equal(m.sum([1, 2, 3.5]), 6.5);
    assert.equal(m.mean([1, 2]), 1.5);
    assert.equal(m.mean([4]), 4);
    assert.equal(m.mean([]), null);
    assert.equal(m.median([3, 1, 2]), 2);
    assert.equal(m.median([4, 1, 3, 2]), 2.5);
    assert.equal(m.median([5]), 5);
    assert.equal(m.median([]), null);
    assert.equal(m.median([-1, -3]), -2);
    const v = [3, 1, 2];
    m.median(v);
    assert.deepEqual(v, [3, 1, 2]);
  }],
  ['stats: percentile', async (ctx) => {
    const m = await ctx.imp('src/stats.js');
    const v = [15, 20, 35, 40, 50];
    assert.equal(m.percentile(v, 0), 15);
    assert.equal(m.percentile(v, 5), 15);
    assert.equal(m.percentile(v, 30), 20);
    assert.equal(m.percentile(v, 40), 20);
    assert.equal(m.percentile(v, 50), 35);
    assert.equal(m.percentile(v, 100), 50);
    assert.equal(m.percentile([50, 15, 40, 20, 35], 75), 40);
    assert.equal(m.percentile([7], 99), 7);
    assert.equal(m.percentile([], 50), null);
    for (const p of [-1, 101, 1.5, '50', undefined, NaN]) {
      assert.throws(() => m.percentile(v, p), RangeError, String(p));
      assert.throws(() => m.percentile([], p), RangeError, String(p));
    }
  }],
  ['stats: variance, stddev, minMax', async (ctx) => {
    const m = await ctx.imp('src/stats.js');
    const v = [2, 4, 4, 4, 5, 5, 7, 9];
    assert.equal(m.variance(v), 4);
    assert.equal(m.stddev(v), 2);
    assert.equal(m.variance([5]), 0);
    assert.equal(m.variance([]), null);
    assert.equal(m.stddev([]), null);
    assert.equal(m.stddev([1, 3]), 1);
    assert.deepEqual(m.minMax([3, -1, 8, 2]), { max: 8, min: -1 });
    assert.deepEqual(m.minMax([4]), { max: 4, min: 4 });
    assert.equal(m.minMax([]), null);
  }],
  ['stats: describe and bad input', async (ctx) => {
    const m = await ctx.imp('src/stats.js');
    assert.deepEqual(m.describe([4, 1, 3, 2]), { count: 4, max: 4, mean: 2.5, median: 2.5, min: 1 });
    assert.deepEqual(m.describe([]), { count: 0, max: null, mean: null, median: null, min: null });
    assert.deepEqual(Object.keys(m.describe([1])), ['count', 'max', 'mean', 'median', 'min']);
    for (const bad of [null, undefined, 'abc', {}, 5, [1, '2'], [NaN], [Infinity], [null], [1, undefined]]) {
      for (const fn of ['sum', 'mean', 'median', 'variance', 'stddev', 'minMax']) assert.throws(() => m[fn](bad), TypeError, fn + ' ' + String(bad));
      assert.throws(() => m.percentile(bad, 50), TypeError);
    }
  }],
  ['sumCounts and groupBy', async (ctx) => {
    const { groupBy, sumCounts } = await ctx.imp('src/util.js');
    assert.deepEqual(sumCounts([]), {});
    const s = sumCounts([{ b: 1 }, { a: 2, b: 3 }, {}]);
    assert.deepEqual(s, { a: 2, b: 4 });
    assert.deepEqual(Object.keys(s), ['a', 'b']);
    const g = groupBy([{ k: 'b', n: 1 }, { k: 'a', n: 2 }, { k: 'b', n: 3 }, { k: 10, n: 4 }], (x) => x.k);
    assert.deepEqual(Object.keys(g), ['10', 'a', 'b']);
    assert.deepEqual(g.b.map((x) => x.n), [1, 3]);
    assert.deepEqual(groupBy([], (x) => x), {});
  }],
]);

import assert from 'node:assert/strict';
import test from 'node:test';
import { parseLog } from '../src/parse.js';
import { floorTo, formatTime, parseDuration, parseTime } from '../src/time.js';
import { mean, median, percentile } from '../src/stats.js';
import { compareStr, groupBy, round, sortedObject, sumCounts } from '../src/util.js';

test('a good line becomes an event', () => {
  const r = parseLog('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"b":1,"a":2}}\n');
  assert.deepEqual(r.errors, []);
  assert.deepEqual(r.events, [{ counts: { a: 2, b: 1 }, id: 'a', kind: 'x', line: 1, t: Date.UTC(2026, 2, 1, 10), time: '2026-03-01T10:00:00Z' }]);
});

test('bad lines give codes', () => {
  const r = parseLog('x\n{"id":"a"}\n{"id":"a","time":"nope","kind":"k"}\n{"id":"a","time":"2026-03-01T10:00:00Z","kind":"k","counts":{"n":-1}}\n');
  assert.deepEqual(r.errors.map((e) => e.code), ['bad-json', 'missing-field', 'bad-time', 'bad-counts']);
});

test('time helpers', () => {
  assert.equal(parseTime('2026-02-30T00:00:00Z'), null);
  assert.equal(formatTime(Date.UTC(2026, 2, 1, 10, 0, 0, 500)), '2026-03-01T10:00:00.500Z');
  assert.equal(floorTo(Date.UTC(2026, 2, 1, 10, 7, 9), 'hour'), Date.UTC(2026, 2, 1, 10));
  assert.equal(parseDuration('1h30m'), 5400000);
});

test('statistics', () => {
  assert.equal(mean([1, 2]), 1.5);
  assert.equal(median([3, 1, 2]), 2);
  assert.equal(percentile([1, 2, 3, 4], 50), 2);
});

test('utilities', () => {
  assert.equal(compareStr('a', 'b'), -1);
  assert.deepEqual(Object.keys(sortedObject({ b: 1, a: 2 })), ['a', 'b']);
  assert.equal(round(1.2345, 2), 1.23);
  assert.deepEqual(sumCounts([{ a: 1 }, { a: 2, b: 1 }]), { a: 3, b: 1 });
  assert.deepEqual(groupBy([1, 2, 3], (n) => n % 2), { 0: [2], 1: [1, 3] });
});

import assert from 'node:assert/strict';
import test from 'node:test';
import { byWindow, countWindow, describeWindowSpec, parseWindowSpec, partitionByWindow, rejectWindow } from '../src/filters/by-window.js';

const ev = (id, time, kind, counts = {}) => ({ counts, id, kind, line: 1, t: Date.parse(time), time });
const EVS = [ev('a', '2026-03-01T10:00:00Z', 'x', { n: 1 }), ev('b', '2026-03-01T10:01:00Z', 'y', { n: 5 })];

test('filters split the list', () => {
  const spec = { from: Date.parse('2026-03-01T10:00:30Z'), to: Date.parse('2026-03-01T10:03:00Z') };
  const { matched, rest } = partitionByWindow(EVS, spec);
  assert.equal(matched.length + rest.length, 2);
  assert.equal(byWindow(EVS, spec).length, countWindow(EVS, spec));
  assert.equal(rejectWindow(EVS, spec).length, rest.length);
});

test('the spec text reads back', () => {
  const spec = parseWindowSpec('2026-03-01T10:00:30Z..2026-03-01T10:03:00Z');
  assert.deepEqual(parseWindowSpec(describeWindowSpec(spec)), spec);
});

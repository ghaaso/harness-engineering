import assert from 'node:assert/strict';
import test from 'node:test';
import { byCount, countCount, describeCountSpec, parseCountSpec, partitionByCount, rejectCount } from '../src/filters/by-count.js';

const ev = (id, time, kind, counts = {}) => ({ counts, id, kind, line: 1, t: Date.parse(time), time });
const EVS = [ev('a', '2026-03-01T10:00:00Z', 'x', { n: 1 }), ev('b', '2026-03-01T10:01:00Z', 'y', { n: 5 })];

test('filters split the list', () => {
  const spec = { max: 12, min: 3, name: 'files' };
  const { matched, rest } = partitionByCount(EVS, spec);
  assert.equal(matched.length + rest.length, 2);
  assert.equal(byCount(EVS, spec).length, countCount(EVS, spec));
  assert.equal(rejectCount(EVS, spec).length, rest.length);
});

test('the spec text reads back', () => {
  const spec = parseCountSpec('files:3..12');
  assert.deepEqual(parseCountSpec(describeCountSpec(spec)), spec);
});

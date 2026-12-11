import assert from 'node:assert/strict';
import test from 'node:test';
import { byKind, countKind, describeKindSpec, parseKindSpec, partitionByKind, rejectKind } from '../src/filters/by-kind.js';

const ev = (id, time, kind, counts = {}) => ({ counts, id, kind, line: 1, t: Date.parse(time), time });
const EVS = [ev('a', '2026-03-01T10:00:00Z', 'x', { n: 1 }), ev('b', '2026-03-01T10:01:00Z', 'y', { n: 5 })];

test('filters split the list', () => {
  const spec = { include: ['deploy*'], exclude: ['deploy.canary'] };
  const { matched, rest } = partitionByKind(EVS, spec);
  assert.equal(matched.length + rest.length, 2);
  assert.equal(byKind(EVS, spec).length, countKind(EVS, spec));
  assert.equal(rejectKind(EVS, spec).length, rest.length);
});

test('the spec text reads back', () => {
  const spec = parseKindSpec('deploy*,!deploy.canary');
  assert.deepEqual(parseKindSpec(describeKindSpec(spec)), spec);
});

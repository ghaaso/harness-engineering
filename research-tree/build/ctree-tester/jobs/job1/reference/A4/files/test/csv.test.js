import { test } from 'node:test';
import assert from 'node:assert/strict';
import { formatCsv } from '../src/format/csv.js';

test('csv of a small summary', () => {
  const s = { count: 2, first: null, kinds: { x: { count: 2, counts: { n: 3 } } }, last: null, totals: { n: 3 } };
  assert.equal(formatCsv(s), 'kind,count,n\nx,2,3\n*,2,3\n');
});

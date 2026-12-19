import { test } from 'node:test';
import assert from 'node:assert/strict';
import { formatLogfmt } from '../src/format/logfmt.js';

test('logfmt of a small summary', () => {
  const s = { count: 2, first: null, kinds: { x: { count: 2, counts: { n: 3 } } }, last: null, totals: { n: 3 } };
  assert.equal(formatLogfmt(s), 'kind=x count=2 n=3\nkind=* count=2 n=3\n');
});

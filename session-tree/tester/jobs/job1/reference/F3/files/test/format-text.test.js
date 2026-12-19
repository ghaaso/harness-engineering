import { test } from 'node:test';
import assert from 'node:assert/strict';
import { formatText } from '../src/format/text.js';

test('text format of an empty summary', () => {
  const out = formatText({ count: 0, first: null, kinds: {}, last: null, totals: {} });
  assert.equal(out, 'events: 0\nfirst: -\nlast: -\n');
});

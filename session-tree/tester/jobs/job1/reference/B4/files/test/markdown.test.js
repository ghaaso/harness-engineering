import { test } from 'node:test';
import assert from 'node:assert/strict';
import { formatMarkdown } from '../src/format/markdown.js';

test('markdown of a small summary', () => {
  const s = { count: 2, first: null, kinds: { x: { count: 2, counts: { n: 3 } } }, last: null, totals: { n: 3 } };
  assert.equal(formatMarkdown(s), '| kind | count | n |\n| --- | ---: | ---: |\n| x | 2 | 3 |\n| **all** | 2 | 3 |\n');
});

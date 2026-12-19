import assert from 'node:assert/strict';
import test from 'node:test';
import { mdCell, formatMarkdown, formatMarkdownEvents, formatMarkdownProblems } from '../src/format/markdown.js';
import { formatWith } from '../src/format/index.js';

const S = { count: 1, first: 'a', kinds: { k: { count: 1, counts: { n: 2 } } }, last: 'a', totals: { n: 2 } };

test('a field or value', () => {
  assert.equal(mdCell('plain'), 'plain');
  assert.equal(mdCell(5), '5');
});

test('the summary form is in the registry', () => {
  assert.equal(formatWith('markdown', S), formatMarkdown(S));
  assert.equal(typeof formatMarkdownEvents([]), 'string');
  assert.equal(typeof formatMarkdownProblems([]), 'string');
});

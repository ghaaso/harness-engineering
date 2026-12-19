import assert from 'node:assert/strict';
import test from 'node:test';
import { logfmtValue, formatLogfmt, formatLogfmtEvents, formatLogfmtProblems } from '../src/format/logfmt.js';
import { formatWith } from '../src/format/index.js';

const S = { count: 1, first: 'a', kinds: { k: { count: 1, counts: { n: 2 } } }, last: 'a', totals: { n: 2 } };

test('a field or value', () => {
  assert.equal(logfmtValue('plain'), 'plain');
  assert.equal(logfmtValue(5), '5');
});

test('the summary form is in the registry', () => {
  assert.equal(formatWith('logfmt', S), formatLogfmt(S));
  assert.equal(typeof formatLogfmtEvents([]), 'string');
  assert.equal(typeof formatLogfmtProblems([]), 'string');
});

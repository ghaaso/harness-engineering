import assert from 'node:assert/strict';
import test from 'node:test';
import { formatJson } from '../src/format/json.js';
import { formatNames, formatWith } from '../src/format/index.js';
import { formatText } from '../src/format/text.js';
import { runValidators, validatorNames } from '../src/validate/index.js';

const S = { count: 1, first: 'a', kinds: { k: { count: 1, counts: { n: 2 } } }, last: 'a', totals: { n: 2 } };

test('text and json forms', () => {
  assert.equal(formatText({ count: 0, first: null, kinds: {}, last: null, totals: {} }), 'events: 0\nfirst: -\nlast: -\n');
  assert.equal(formatJson({ b: 1, a: [{ d: 1, c: 2 }] }), '{\n  "a": [\n    {\n      "c": 2,\n      "d": 1\n    }\n  ],\n  "b": 1\n}\n');
});

test('the registries', () => {
  assert.ok(formatNames().includes('text'));
  assert.equal(formatWith('text', S), formatText(S));
  assert.throws(() => formatWith('nope', S), RangeError);
  assert.deepEqual(runValidators([], []), []);
  assert.ok(Array.isArray(validatorNames()));
});

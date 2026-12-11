import assert from 'node:assert/strict';
import test from 'node:test';
import { parseArgs } from '../src/cli/args.js';
import { kindNames, readKind } from '../src/kinds/index.js';
import { parseLog } from '../src/parse.js';
import { summarize } from '../src/summary.js';

test('summary counts and sums', () => {
  const { events } = parseLog('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"n":1}}\n{"id":"b","time":"2026-03-01T10:00:05Z","kind":"y","counts":{"n":2}}\n');
  const s = summarize(events);
  assert.equal(s.count, 2);
  assert.deepEqual(s.totals, { n: 3 });
  assert.equal(s.last, '2026-03-01T10:00:05Z');
});

test('parseArgs', () => {
  assert.deepEqual(parseArgs(['f', '--strict'], { flags: ['strict'] }), { files: ['f'], opts: { strict: true } });
  assert.deepEqual(parseArgs(['--n=3', 'f'], { options: { n: Number } }), { files: ['f'], opts: { n: 3 } });
  assert.deepEqual(parseArgs(['--x'], {}), { error: 'unknown option --x' });
});

test('the registry', () => {
  assert.throws(() => readKind('no-such-kind', ''), RangeError);
  assert.ok(Array.isArray(kindNames()));
});

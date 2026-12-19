import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { parseLog } from '../src/parse.js';
import { summarize } from '../src/summary.js';

const LOG = [
  '{"id":"a","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"n":2}}',
  '{"id":"b","time":"2026-03-01T10:00:05Z","kind":"y","counts":{"n":3,"m":1}}',
  '{"id":"c","time":"2026-03-01T10:00:09Z","kind":"x","counts":{"m":4}}',
].join('\n');

test('summarize totals', () => {
  const s = summarize(parseLog(LOG).events);
  assert.equal(s.count, 3);
  assert.equal(s.first, '2026-03-01T10:00:00Z');
  assert.equal(s.last, '2026-03-01T10:00:09Z');
  assert.deepEqual(s.totals, { m: 5, n: 5 });
  assert.equal(s.kinds.x.count, 2);
});

test('summary subcommand prints json', () => {
  const r = spawnSync('node', ['bin/evlog.js', 'summary', 'fixtures/sample.jsonl'], { encoding: 'utf8' });
  assert.equal(r.status, 0);
  assert.equal(JSON.parse(r.stdout).count, 4);
});

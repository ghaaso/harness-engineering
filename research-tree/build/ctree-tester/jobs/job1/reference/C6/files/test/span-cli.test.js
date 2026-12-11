import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';

test('span subcommand', () => {
  const r = spawnSync('node', ['bin/evlog.js', 'span', 'fixtures/sample.jsonl'], { encoding: 'utf8' });
  assert.equal(r.status, 0);
  assert.equal(JSON.parse(r.stdout).ms, 120500);
});

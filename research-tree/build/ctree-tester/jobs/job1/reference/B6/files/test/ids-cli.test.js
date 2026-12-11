import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';

test('ids subcommand', () => {
  const r = spawnSync('node', ['bin/evlog.js', 'ids', 'fixtures/sample.jsonl', '--limit', '2'], { encoding: 'utf8' });
  assert.equal(r.status, 0);
  assert.equal(r.stdout, 'e1\ne2\n');
});

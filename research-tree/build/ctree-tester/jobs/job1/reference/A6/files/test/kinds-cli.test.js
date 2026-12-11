import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';

test('kinds subcommand', () => {
  const r = spawnSync('node', ['bin/evlog.js', 'kinds', 'fixtures/sample.jsonl'], { encoding: 'utf8' });
  assert.equal(r.status, 0);
  assert.equal(r.stdout, 'deploy\t2\nbuild\t1\nrequest\t1\n');
});

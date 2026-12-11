import test from 'node:test';
import assert from 'node:assert';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';

test('mustache-lint', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'c6-'));
  fs.writeFileSync(path.join(dir, 'ok.mustache'), '{{#a}}x{{/a}}');
  fs.writeFileSync(path.join(dir, 'bad.mustache'), '{{#a}}x');
  assert.strictEqual(spawnSync(process.execPath, ['bin/mustache-lint', path.join(dir, 'ok.mustache')]).status, 0);
  assert.strictEqual(spawnSync(process.execPath, ['bin/mustache-lint', path.join(dir, 'bad.mustache')]).status, 1);
});

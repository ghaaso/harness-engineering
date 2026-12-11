import test from 'node:test';
import assert from 'node:assert';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';

test('mustache-json renders', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'a6-'));
  fs.writeFileSync(path.join(dir, 't.mustache'), 'Hi {{n}}');
  fs.writeFileSync(path.join(dir, 'd.json'), '{"n":"x"}');
  const r = spawnSync(process.execPath, ['bin/mustache-json', path.join(dir, 't.mustache'), path.join(dir, 'd.json')], { encoding: 'utf8' });
  assert.strictEqual(r.stdout, 'Hi x');
});

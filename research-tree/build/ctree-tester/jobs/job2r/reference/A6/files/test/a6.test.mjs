import test from 'node:test';
import assert from 'node:assert';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'a6-'));
const T = path.join(dir, 't.mustache');
const D = path.join(dir, 'd.json');
fs.writeFileSync(T, 'Hi {{n}}{{>p}}');
fs.writeFileSync(D, '{"n":"x"}');
fs.mkdirSync(path.join(dir, 'p'));
fs.writeFileSync(path.join(dir, 'p', 'p.mustache'), '!');
const run = (...a) => spawnSync(process.execPath, ['bin/mustache-json', ...a], { encoding: 'utf8' });

test('renders', () => {
  assert.strictEqual(run(T, D).stdout, 'Hi x');
  assert.strictEqual(run(T, D, '--partials', path.join(dir, 'p')).stdout, 'Hi x!');
});
test('variables and output file', () => {
  assert.strictEqual(run(T, D, '--var', 'n=y').stdout, 'Hi y');
  const out = path.join(dir, 'o.txt');
  assert.strictEqual(run(T, D, '--out', out).stdout, '');
  assert.strictEqual(fs.readFileSync(out, 'utf8'), 'Hi x');
});
test('errors', () => {
  assert.strictEqual(run(T, D, '--nope').status, 64);
  assert.strictEqual(run('--help').status, 0);
  const r = run(T, D, '--strict-all', '--json-errors');
  assert.strictEqual(JSON.parse(r.stderr).code, 'MISSING_PARTIAL');
});

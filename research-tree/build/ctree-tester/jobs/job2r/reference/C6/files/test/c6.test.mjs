import test from 'node:test';
import assert from 'node:assert';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'c6-'));
const ok = path.join(dir, 'ok.mustache');
const bad = path.join(dir, 'bad.mustache');
fs.writeFileSync(ok, '{{a | trim}} {{#l}}{{b}}{{/l}}');
fs.writeFileSync(bad, 'x\n{{#a}}');
const lint = (...a) => spawnSync(process.execPath, ['bin/mustache-lint', ...a], { encoding: 'utf8' });

test('text lines and status', () => {
  assert.strictEqual(lint(ok).stdout, ok + ': ok\n');
  const r = lint(bad, ok);
  assert.strictEqual(r.status, 1);
  assert.ok(r.stdout.startsWith(bad + ': ') && r.stdout.endsWith(ok + ': ok\n'));
});
test('json, summary, vars, filters', () => {
  const j = lint('--format', 'json', '--vars', ok, bad).stdout.trim().split('\n').map((l) => JSON.parse(l));
  assert.deepStrictEqual(j[0], { file: ok, ok: true, vars: ['a'] });
  assert.strictEqual(j[1].code, 'UNCLOSED_SECTION');
  assert.strictEqual(lint('--summary', ok, bad).stdout.split('\n').slice(-2)[0], '2 files, 1 failed');
  fs.writeFileSync(path.join(dir, 'f.mustache'), '{{#a}}{{b | nope}}{{/a}}');
  assert.ok(lint('--check-filters', path.join(dir, 'f.mustache')).stdout.includes('unknown filter "nope"'));
});
test('stdin, recursive and arguments', () => {
  assert.strictEqual(spawnSync(process.execPath, ['bin/mustache-lint', '-'], { input: '{{a}}', encoding: 'utf8' }).stdout, '<stdin>: ok\n');
  assert.ok(lint('-r', dir).stdout.split('\n')[0].startsWith(dir + '/'));
  assert.strictEqual(lint('--nope', ok).status, 64);
  assert.strictEqual(lint('--help').status, 0);
});

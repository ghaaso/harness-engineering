import test from 'node:test';
import assert from 'node:assert/strict';
import { buildCommand } from './run-in-image.mjs';

const base = { kit: 'K', lane: 'L', image: 'd2-embed-gpu:4', copy: 'C:/c', pyArgs: ['-m', 'pytest'] };

test('network is always none, exactly once', () => {
  const c = buildCommand(base).join(' ');
  assert.equal((c.match(/--network/g) || []).length, 1);
  assert.match(c, /--network none/);
});
test('gpu flag only when asked', () => {
  assert.ok(!buildCommand(base).includes('--gpus'));
  assert.ok(buildCommand({ ...base, gpu: true }).includes('--gpus'));
});
test('goes through the lane', () => {
  const c = buildCommand(base);
  assert.equal(c[0], 'K/kit-queue.exe');
  assert.ok(c.includes('--dir') && c.includes('L'));
});
test('missing kit or args raises', () => {
  assert.throws(() => buildCommand({ ...base, kit: undefined }));
  assert.throws(() => buildCommand({ ...base, pyArgs: [] }));
});

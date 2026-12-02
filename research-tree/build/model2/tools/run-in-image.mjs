// Test runner for the model build: runs one command in d2-embed-gpu:4 with the network off, through the lane.
// usage: node run-in-image.mjs [--gpu] <copy dir> <python args...>
//   e.g. node run-in-image.mjs C:/model-build/units/mb-ENV -m pytest -q research-tree/build/model2/tests/env/test_wheel_lock.py
import { fileURLToPath } from "node:url";
import path from "node:path";
// Environment: KIT (dir of kit-queue.exe, required), LANE (default C:/model-build/repo/.harness/lane), IMAGE (default d2-embed-gpu:4).
// No fallback: a missing setting raises. The network option is fixed to none; nothing here can turn it on.
import { spawnSync } from 'node:child_process';

export function buildCommand({ kit, lane, image, copy, gpu, pyArgs, capacity = 4, timeoutS = 600 }) {
  if (!kit) throw new Error('KIT is not set (directory holding kit-queue.exe)');
  if (!copy) throw new Error('copy dir missing');
  if (!pyArgs || pyArgs.length === 0) throw new Error('no python arguments');
  const docker = ['docker', 'run', '--rm', '--network', 'none'];
  if (gpu) docker.push('--gpus', 'all');
  docker.push('-v', `${copy}:/w`, '-w', '/w', '-e', 'PYTHONPATH=/w/research-tree/build/model2/',
    '--entrypoint', 'python', image, ...pyArgs);
  const q = [`${kit}/kit-queue.exe`, '--dir', lane, '--capacity', String(capacity), '--timeout-s', String(timeoutS), '--', ...docker];
  return q;
}

if (process.argv[1] && fileURLToPath(import.meta.url) === path.resolve(process.argv[1])) {
  const a = process.argv.slice(2);
  const gpu = a[0] === '--gpu';
  if (gpu) a.shift();
  const [copy, ...pyArgs] = a;
  const cmd = buildCommand({
    kit: process.env.KIT, lane: process.env.LANE ?? 'C:/model-build/repo/.harness/lane',
    image: process.env.IMAGE ?? 'd2-embed-gpu:4', copy, gpu, pyArgs,
  });
  const r = spawnSync(cmd[0], cmd.slice(1), { stdio: 'inherit', env: { ...process.env, MSYS_NO_PATHCONV: '1' } });
  process.exit(r.status ?? 1);
}

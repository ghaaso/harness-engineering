// Loading the work copy's library (read-only mount) and running its programs.
import path from 'node:path';
import fs from 'node:fs';
import os from 'node:os';
import { createRequire } from 'node:module';
import { spawnSync } from 'node:child_process';

export function loadLib(work) {
  const req = createRequire(path.join(work, 'x.js'));
  return req(path.join(work, 'lib', 'index.js'));
}
export function reqFrom(work, rel) {
  return createRequire(path.join(work, 'x.js'))(path.join(work, rel));
}
export function copyWork(work) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'w-'));
  fs.cpSync(work, dir, { recursive: true, filter: (s) => !s.split(path.sep).includes('.git') });
  return dir;
}
export function tmpdir() { return fs.mkdtempSync(path.join(os.tmpdir(), 't-')); }
// The work folder is mounted read-only: programs of the work run in a writable copy (one per process), not in it.
const copies = new Map();
export function node(work, args, opts = {}) {
  if (!copies.has(work)) copies.set(work, copyWork(work));
  const r = spawnSync(process.execPath, args, { cwd: copies.get(work), encoding: 'utf8', timeout: 30000, ...opts });
  return { status: r.status, stdout: r.stdout, stderr: r.stderr };
}
export function isMustacheError(e, lib) {
  return !!e && e instanceof Error && typeof lib.MustacheError === 'function' && e instanceof lib.MustacheError && /^[A-Z][A-Z0-9]*(_[A-Z0-9]+)*$/.test(e.code || '');
}
export function spawn(cmd, args, opts = {}) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', timeout: 30000, ...opts });
  return { status: r.status, stdout: r.stdout, stderr: r.stderr };
}

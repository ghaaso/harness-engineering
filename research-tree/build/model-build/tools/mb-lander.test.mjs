// Tests of mb-lander.mjs check, the model build's landing check (mb-G0 repair, 2026-12-02;
// research-tree/build/model-build/G0-REPAIR-NOTES.md, item 4). Run: node --test research-tree/build/model-build/tools/mb-lander.test.mjs
// Each case copies mb-lander.mjs and mb-rules.mjs into a temporary tree (so the row is read from that tree's
// research-tree/build/model-plan/), makes a landing copy whose HEAD carries "Land-Unit: <unit>", and puts a stand-in
// `docker` script first on PATH: no Docker runs. The stand-in logs each call, answers `info` (or fails it when
// STANDIN_DOWN is set) and fails a `run` whose words hold FAILME. Each case names the break it catches: a check that
// reports success when a row test fails, that runs a refused command, or that counts a dead engine as a result.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync, execFileSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, copyFileSync, writeFileSync, readFileSync, rmSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname, delimiter } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const made = [];
after(() => { for (const d of made) rmSync(d, { recursive: true, force: true }); });
const OK = 'docker run --rm --network none -v $MB_COPY:/w -w /w d2-embed-gpu:3 python -m unittest';
const BAD = 'docker run --rm --network none -v $MB_COPY:/w -w /w d2-embed-gpu:3 python FAILME';

function fixture({ tests = [OK], trailer = 'mb-T', down = false } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'mb-lander-'));
  made.push(dir);
  const tools = join(dir, 'research-tree', 'build', 'model-build', 'tools');
  mkdirSync(tools, { recursive: true });
  for (const f of ['mb-lander.mjs', 'mb-rules.mjs']) copyFileSync(join(here, f), join(tools, f));
  mkdirSync(join(dir, 'research-tree', 'build', 'model-plan'), { recursive: true });
  writeFileSync(join(dir, 'research-tree', 'build', 'model-plan', 'mb-T.json'), JSON.stringify({ unit: 'mb-T', kind: 'build', model: 'sonnet', tests }));
  const bin = join(dir, 'bin');
  mkdirSync(bin);
  writeFileSync(join(bin, 'docker'), [
    '#!/bin/sh',
    'echo "$* | MB_COPY=$MB_COPY" >> "$STANDIN_LOG"',
    'if [ "$1" = info ]; then [ -n "$STANDIN_DOWN" ] && { echo engine down >&2; exit 1; }; echo 99.0-standin; exit 0; fi',
    'case "$*" in *FAILME*) echo a test failed; exit 3;; esac',
    'echo ok; exit 0', ''].join('\n'));
  const copy = join(dir, 'copy');
  mkdirSync(copy);
  const git = (...a) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', '-c', 'commit.gpgsign=false', ...a], { cwd: copy, stdio: 'pipe' });
  git('init', '-q');
  git('commit', '--allow-empty', '-q', '-m', 'land', ...(trailer ? ['-m', `Land-Unit: ${trailer}`] : []));
  return { dir, copy, bin, lander: join(tools, 'mb-lander.mjs'), log: join(dir, 'standin.log'), down };
}
function check(fx) {
  const env = { ...process.env, STANDIN_LOG: fx.log };
  const pk = Object.keys(env).find((k) => k.toUpperCase() === 'PATH') || 'PATH';
  env[pk] = fx.bin + delimiter + env[pk];
  if (fx.down) env.STANDIN_DOWN = '1'; else delete env.STANDIN_DOWN;
  const r = spawnSync(process.execPath, [fx.lander, 'check'], { cwd: fx.copy, env, encoding: 'utf8', timeout: 60000 });
  const calls = existsSync(fx.log) ? readFileSync(fx.log, 'utf8').trim().split('\n').filter(Boolean) : [];
  return { code: r.status, out: (r.stdout || '') + (r.stderr || ''), calls, runs: calls.filter((c) => c.startsWith('run ')) };
}

test('every row test passes: exit 0, each run once through the stand-in with MB_COPY the landing copy', () => {
  const fx = fixture({ tests: [OK, OK] });
  const r = check(fx);
  assert.equal(r.code, 0, r.out);
  assert.match(r.out, /# landing check: pass/);
  assert.match(r.calls[0], /^info /);
  assert.equal(r.runs.length, 2);
  assert.ok(r.runs.every((c) => c.toLowerCase().includes(`mb_copy=${fx.copy.replace(/\\/g, '/').toLowerCase()}`)), r.calls.join('\n'));
});
test('a failing row test fails the check (exit 1), also when a later test passes; every test still runs', () => {
  const one = check(fixture({ tests: [BAD] }));
  assert.equal(one.code, 1, one.out); assert.match(one.out, /# landing check: FAIL/); assert.match(one.out, /row test exit 3/);
  const first = check(fixture({ tests: [BAD, OK] }));
  assert.equal(first.code, 1, first.out); assert.match(first.out, /# landing check: FAIL/); assert.equal(first.runs.length, 2);
  const last = check(fixture({ tests: [OK, BAD] }));
  assert.equal(last.code, 1, last.out);
});
test('a refused row test (network on) fails the check before any docker call', () => {
  const r = check(fixture({ tests: [OK, 'docker run --rm --network host d2-embed-gpu:3 python -V'] }));
  assert.equal(r.code, 1, r.out); assert.match(r.out, /refused row test/); assert.equal(r.calls.length, 0);
});
test('an engine that does not answer is no result (exit 75), and no row test runs', () => {
  const r = check(fixture({ down: true }));
  assert.equal(r.code, 75, r.out); assert.match(r.out, /does not answer/); assert.equal(r.runs.length, 0);
});
test('no Land-Unit trailer, or a row with no tests, fails the check', () => {
  const a = check(fixture({ trailer: null }));
  assert.equal(a.code, 1, a.out); assert.match(a.out, /no Land-Unit trailer/);
  const b = check(fixture({ tests: [] }));
  assert.equal(b.code, 1, b.out); assert.match(b.out, /has no tests/); assert.equal(b.calls.length, 0);
});

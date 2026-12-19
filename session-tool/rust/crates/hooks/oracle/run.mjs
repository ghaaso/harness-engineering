// The oracle of step 3.1 for one hook, or all: runs the hook's own test file against harness-hooks (redirect.mjs).
//
//   node docs/program/monitor/round9/rust/crates/hooks/oracle/run.mjs <hook>|--all [--exe <harness-hooks.exe>]
//
// The program: --exe, else HARNESS_HOOKS_EXE, else <CARGO_TARGET_DIR or C:/rust-work/target>/debug/harness-hooks.exe.
// Prints one line a hook (pass and fail counts from the test runner's summary) and exits 0 only when every test file
// passed. On the skeleton (every hook lets every call through) the refusal cases fail: that shows the oracle bites.
// The recorded payloads (C:/rust-work/fixtures/<stamp>/hooks/) are compared by FM-01.hooks in checks/, not here.
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { NAMES } from './redirect.mjs';

const here = dirname(fileURLToPath(import.meta.url));
let root = here;
while (!existsSync(join(root, '.claude', 'hooks', 'tier-routes.json')) && dirname(root) !== root) root = dirname(root);
const hooksDir = join(root, '.claude', 'hooks');

// The test file that is each hook's oracle: its own, or the record guard's selftest (which also covers library-start).
const testOf = (h) => (existsSync(join(hooksDir, `${h}.test.mjs`)) ? join(hooksDir, `${h}.test.mjs`) : join(hooksDir, 'selftest.mjs'));

const argv = process.argv.slice(2);
const ei = argv.indexOf('--exe');
const exe = resolve(ei >= 0 ? argv[ei + 1] : process.env.HARNESS_HOOKS_EXE
  || join(process.env.CARGO_TARGET_DIR || 'C:/rust-work/target', 'debug', 'harness-hooks.exe'));
const hooks = argv.includes('--all') ? [...NAMES] : argv.filter((a, i) => !a.startsWith('--') && (ei < 0 || i !== ei + 1));
const unknown = hooks.filter((h) => !NAMES.has(h));
if (hooks.length === 0 || unknown.length) { process.stderr.write(`oracle: name a hook of ${[...NAMES].join(', ')} or --all\n`); process.exit(1); }
if (!existsSync(exe)) { process.stderr.write(`oracle: no program ${exe}\n`); process.exit(1); }

let failed = 0;
for (const h of hooks) {
  const file = testOf(h);
  const r = spawnSync(process.execPath, ['--import', pathToFileURL(join(here, 'redirect.mjs')).href, file], {
    cwd: root, encoding: 'utf8', env: { ...process.env, HARNESS_HOOKS_EXE: exe }, timeout: 600000, maxBuffer: 64 << 20,
  });
  const out = `${r.stdout || ''}\n${r.stderr || ''}`;
  // The test files print their own summary ("9 passed, 11 failed") or node:test's ("# pass 9", "ℹ pass 9").
  const own = [...out.matchAll(/(\d+) passed, (\d+) failed/g)].pop();
  const count = (k) => (own ? own[k === 'pass' ? 1 : 2] : (out.match(new RegExp(`^(?:#|ℹ) ${k} (\\d+)$`, 'm')) || [])[1] ?? '?');
  if (r.status !== 0) failed += 1;
  process.stdout.write(`${h}\t${file.slice(root.length + 1).replace(/\\/g, '/')}\texit ${r.status}\tpass ${count('pass')}\tfail ${count('fail')}\n`);
}
process.exit(failed ? 1 : 0);

// Preload for the oracle of step 3.1 (`node --import <this file> <a hook's test file>`). Every start of
// `node <clone>/.claude/hooks/<hook>.mjs [args]` that the test file makes, for a hook harness-hooks has, becomes
// `<HARNESS_HOOKS_EXE> <hook> --clone=<clone> [args]`, so the hook's own test file, unchanged, judges the Rust program
// (FM-01: the expected values are the JavaScript's own tests, never the new code's). Without HARNESS_HOOKS_EXE nothing
// changes. The hook files are read, never written.
import { createRequire, syncBuiltinESMExports } from 'node:module';
import { basename, dirname, resolve } from 'node:path';

const require = createRequire(import.meta.url);
const cp = require('node:child_process');

export const NAMES = new Set(['window-ceiling', 'tier-hook', 'record-guard', 'plan-gate', 'count-gate', 'fanout-gate',
  'creep-gate', 'migration-gate', 'owner-report', 'journal-watch', 'library-start']);
const EXE = process.env.HARNESS_HOOKS_EXE || '';

const isNode = (cmd) => cmd === process.execPath || /^node(\.exe)?$/i.test(basename(String(cmd)));

// [program, args] for a start of a hook this program has, or null for any other start.
function swap(cmd, args) {
  if (!EXE || !isNode(cmd) || !Array.isArray(args) || args.length === 0) return null;
  const file = String(args[0]);
  const m = basename(file).match(/^([a-z-]+)\.mjs$/);
  if (!m || !NAMES.has(m[1]) || !/[\\/]\.claude[\\/]hooks[\\/][a-z-]+\.mjs$/.test(file)) return null;
  const clone = resolve(dirname(file), '..', '..');
  return [EXE, [m[1], `--clone=${clone}`, ...args.slice(1)]];
}

for (const fn of ['spawnSync', 'spawn', 'execFileSync', 'execFile']) {
  const original = cp[fn];
  cp[fn] = function redirected(cmd, args, ...rest) {
    const s = swap(cmd, args);
    return s ? original.call(this, s[0], s[1], ...rest) : original.call(this, cmd, args, ...rest);
  };
}
syncBuiltinESMExports();

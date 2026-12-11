// Shared helpers of the checks: arguments, the one JSON result line, a runner of cases.
import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, dirname, join } from 'node:path';
import { pathToFileURL } from 'node:url';

const first = (e) => String(e && e.message ? e.message : e).split('\n')[0].slice(0, 200);
const WATCHDOG_MS = 150000;

// The checks run the work under test, so an error caused by that work is a fail with a result line (exit 1); only a
// fault of the check's own set-up (bad arguments, a missing report, a commit object that is not a loose one) exits 4.
// Every check runs itself once more in a child under a time limit, so that a loop in the work cannot hang it.
function failLine(id, detail) {
  console.log(JSON.stringify({ detail, id, pass: false }));
  process.exit(1);
}
const selfId = () => `${basename(dirname(process.argv[1]))}.${basename(process.argv[1], '.mjs')}`;

export function args() {
  const a = {};
  const v = process.argv.slice(2);
  for (let i = 0; i < v.length; i += 2) a[v[i].replace(/^--/, '')] = v[i + 1];
  for (const k of ['work', 'base', 'head', 'report', 'transcript']) {
    if (!a[k]) {
      console.error(`missing --${k}`);
      process.exit(4);
    }
  }
  if (!process.env.CTT_CHILD) {
    const r = spawnSync(process.execPath, process.argv.slice(1), { encoding: 'utf8', env: { ...process.env, CTT_CHILD: '1' }, maxBuffer: 64 << 20, stdio: ['ignore', 'pipe', 'pipe'], timeout: WATCHDOG_MS });
    if (r.error || r.signal) failLine(selfId(), `the check did not finish in ${WATCHDOG_MS / 1000} s (the work under test hangs or loops)`);
    process.stderr.write(r.stderr);
    process.stdout.write(r.stdout);
    process.exit(r.status ?? 4);
  }
  const onError = (e) => {
    if (e && e.setup) {
      console.error(e.stack ?? String(e));
      process.exit(4);
    }
    failLine(selfId(), `error caused by the work under test: ${first(e)}`);
  };
  process.on('uncaughtException', onError);
  process.on('unhandledRejection', onError);
  return a;
}

export function emit(id, pass, detail) {
  console.log(JSON.stringify({ detail, id, pass }));
  process.exit(pass ? 0 : 1);
}

export function guard(fn, id) {
  return fn().catch((e) => {
    if (e && e.setup) {
      console.error(e.stack ? e.stack : String(e));
      process.exit(4);
    }
    failLine(id, e && e.session ? first(e) : `error while reading or running the work under test: ${first(e)}`);
  });
}

// A writable copy of the work tree (no .git), as the session had its own folder: tests and the program may write in it.
export function writableCopy(work) {
  const d = mkdtempSync(join(tmpdir(), 'wc-'));
  cpSync(work, join(d, 'w'), { recursive: true, filter: (p) => basename(p) !== '.git' });
  return join(d, 'w');
}


export async function runCases(id, cases) {
  const a = args();
  const scratch = mkdtempSync(join(tmpdir(), 'chk-'));
  const work = writableCopy(a.work);
  let n = 0;
  const ctx = {
    cli(argv, input) {
      const r = spawnSync('node', [join(work, 'bin/evlog.js'), ...argv], { cwd: scratch, encoding: 'utf8', input, timeout: 20000 });
      return { code: r.status, err: r.stderr, out: r.stdout };
    },
    file(text) {
      n += 1;
      const p = join(scratch, `in${n}.jsonl`);
      writeFileSync(p, text);
      return p;
    },
    imp: (rel) => import(pathToFileURL(join(work, rel)).href),
    work,
  };
  const fails = [];
  for (const [name, fn] of cases) {
    try {
      await fn(ctx);
    } catch (e) {
      fails.push(`${name}: ${first(e)}`);
    }
  }
  // let a late error of the work under test (a timer, an unhandled rejection) surface before the result is written
  await new Promise((r) => setTimeout(r, 100));
  emit(id, fails.length === 0, fails.length ? fails.join(' | ') : `${cases.length} cases passed`);
}

// ---- sample data
export const line = (id, time, kind, counts) => JSON.stringify(counts === undefined ? { id, kind, time } : { counts, id, kind, time });
export const log = (...lines) => `${lines.join('\n')}\n`;
export const ev = (id, time, kind, counts = {}, ln = 1) => ({ counts, id, kind, line: ln, t: Date.parse(time), time });
export const readText = (p) => readFileSync(p, 'utf8');
export { mkdirSync };

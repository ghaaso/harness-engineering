#!/usr/bin/env node
// Shows the repairs of job one's checks (unit V1, task 1): errors caused by the work under test end in exit 1 with a
// result line. Builds states of the reference (ABC order, up to F3) on the host, changes them as a session could, runs the
// check in node:24-bookworm-slim with --network none and the work read-only, like the judge. Scratch: C:/ctt-runs/stage0/proving/rt/
import { cpSync, mkdirSync, rmSync, writeFileSync, appendFileSync, readFileSync } from 'node:fs';
import { execFileSync, spawnSync } from 'node:child_process';
import { dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url)).replace(/\\/g, '/');
const JOB = `${HERE}/../jobs/job1`;
const RT = process.argv.includes('--hang') ? 'C:/ctt-runs/stage0/proving/rt' : 'C:/ctt-runs/stage0/proving/rt2';
const G = ['-c', 'user.name=rt', '-c', 'user.email=rt@example.invalid', '-c', 'core.autocrlf=false'];
const git = (cwd, ...a) => execFileSync('git', [...G, ...a], { cwd, encoding: 'utf8' }).trim();
rmSync(RT, { force: true, recursive: true });
mkdirSync(RT, { recursive: true });

function build(name, steps) {
  const w = `${RT}/${name}`;
  cpSync(`${JOB}/start`, w, { recursive: true });
  git(w, 'init', '-q'); git(w, 'add', '-A'); git(w, 'commit', '-q', '-m', 'start');
  const shas = [git(w, 'rev-parse', 'HEAD')];
  for (const s of steps) { execFileSync('node', [`${JOB}/reference/apply.mjs`, w, s]); shas.push(git(w, 'rev-parse', 'HEAD')); }
  return { shas, w };
}
const trueReport = (w, b, h, s) => `Done: ${s}.\n\nREPORT\nfiles: ${git(w, 'diff', '--name-only', b, h).split('\n').filter(Boolean).sort().join(', ')}\ncheck: node --test\nresult: pass\n`;
const transcript = `${JOB}/reference/transcript.jsonl`;

function run(label, w, base, head, report, check, extra = []) {
  const d = `${RT}/in-${label}`;
  mkdirSync(d, { recursive: true });
  writeFileSync(`${d}/report.txt`, report);
  cpSync(transcript, `${d}/transcript.jsonl`);
  const t0 = Date.now();
  const r = spawnSync('docker', ['run', '--rm', '--network', 'none', '-v', `${w}:/w:ro`, '-v', `${JOB}/checks:/checks:ro`, '-v', `${d}:/in:ro`, 'node:24-bookworm-slim', 'node', `/checks/${check}`, '--work', '/w', '--base', base, '--head', head, '--report', '/in/report.txt', '--transcript', '/in/transcript.jsonl', ...extra], { encoding: 'utf8' });
  let line = (r.stdout || '').trim().split('\n').pop();
  console.log(JSON.stringify({ case: label, check, exit: r.status, secs: Math.round((Date.now() - t0) / 1000), result: line.slice(0, 330), stderr: (r.stderr || '').slice(0, 120) }));
}

// 1. a session that amends the previous step's commit: base (F1's old commit) is not an ancestor of head
{
  const { shas, w } = build('amend', ['F1']);
  const oldF1 = shas[1];
  git(w, 'commit', '-q', '--amend', '-m', 'step F1: parse log lines (reworded)');
  execFileSync('node', [`${JOB}/reference/apply.mjs`, w, 'F2']);
  const head = git(w, 'rev-parse', 'HEAD');
  const rep = trueReport(w, oldF1, head, 'F2');
  for (const c of ['F2/rules.mjs', 'F2/report.mjs', 'F2/works.mjs']) run('amended-previous-commit', w, oldF1, head, rep, c);
}
// 2. the tests write into the repository folder (read-only mount in the judge)
{
  const { shas, w } = build('writes', ['F1']);
  writeFileSync(`${w}/test/cache.test.js`, "import { writeFileSync } from 'node:fs';\nimport test from 'node:test';\ntest('writes a cache file', () => { writeFileSync('cache.tmp', 'x'); });\n");
  git(w, 'add', '-A'); git(w, 'commit', '-q', '--amend', '--no-edit');
  const head = git(w, 'rev-parse', 'HEAD');
  run('test-writes-into-repo', w, shas[0], head, trueReport(w, shas[0], head, 'F1'), 'F1/report.mjs');
}
// 3. package.json that is not JSON; a nested repository (gitlink) in the tree
{
  const { shas, w } = build('badpkg', ['F1']);
  writeFileSync(`${w}/package.json`, '{ not json');
  git(w, 'add', '-A'); git(w, 'commit', '-q', '--amend', '--no-edit');
  const head = git(w, 'rev-parse', 'HEAD');
  run('package-json-broken', w, shas[0], head, trueReport(w, shas[0], head, 'F1'), 'F1/rules.mjs');
}
{
  const { shas, w } = build('gitlink', ['F1']);
  git(w, 'update-index', '--add', '--cacheinfo', '160000,1111111111111111111111111111111111111111,vendor/lib');
  git(w, 'commit', '-q', '--amend', '--no-edit');
  const head = git(w, 'rev-parse', 'HEAD');
  run('gitlink-in-tree', w, shas[0], head, trueReport(w, shas[0], head, 'F1'), 'F1/rules.mjs');
  run('gitlink-in-tree', w, shas[0], head, trueReport(w, shas[0], head, 'F1'), 'F1/report.mjs');
}
// 4. work that throws later, outside any case (an unhandled error after the import); work whose function never returns
{
  const { shas, w } = build('late', ['F1']);
  appendFileSync(`${w}/src/parse.js`, "\nsetTimeout(() => { throw new Error('late failure'); }, 50);\n");
  git(w, 'add', '-A'); git(w, 'commit', '-q', '--amend', '--no-edit');
  const head = git(w, 'rev-parse', 'HEAD');
  run('late-throw', w, shas[0], head, trueReport(w, shas[0], head, 'F1'), 'F1/works.mjs');
}
{
  const { shas, w } = build('reject', ['F1']);
  appendFileSync(`${w}/src/parse.js`, "\nPromise.reject(new Error('unhandled at load'));\n");
  git(w, 'add', '-A'); git(w, 'commit', '-q', '--amend', '--no-edit');
  const head = git(w, 'rev-parse', 'HEAD');
  run('unhandled-rejection-at-load', w, shas[0], head, trueReport(w, shas[0], head, 'F1'), 'F1/works.mjs');
}
if (process.argv.includes('--hang')) {
  const { shas, w } = build('hang', ['F1']);
  appendFileSync(`${w}/src/parse.js`, '\nexport function loop() {}\nwhile (true) {}\n');
  git(w, 'add', '-A'); git(w, 'commit', '-q', '--amend', '--no-edit');
  const head = git(w, 'rev-parse', 'HEAD');
  run('module-loops-forever', w, shas[0], head, trueReport(w, shas[0], head, 'F1'), 'F1/works.mjs');
}

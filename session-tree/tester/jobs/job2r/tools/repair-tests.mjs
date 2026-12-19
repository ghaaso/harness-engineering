#!/usr/bin/env node
// Shows the V2 repairs of job two's checks: an error caused by the work ends in exit 1 with a result line; only the check's
// own fault ends in exit 2. Builds the reference state F1 F2 F3 (order ABC) on the host, changes it as a session could, runs
// all of F3's checks in node:24-bookworm-slim (--network none, work read-only) as tools/batch.mjs does.
// Scratch: C:/ctt-runs/stage1-pre/proving-job2r/rt/ ; result: <scratch>/result.json ; exit 1 if an expectation fails.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';

const here = path.dirname(fileURLToPath(import.meta.url));
const J = path.join(here, '..');
const RT = 'C:/ctt-runs/stage1-pre/proving-job2r/rt';
const manifest = JSON.parse(fs.readFileSync(path.join(J, 'checks/manifest.json'), 'utf8'));
const G = ['-c', 'core.autocrlf=false', '-c', 'user.name=rt', '-c', 'user.email=rt@example.invalid'];
const git = (cwd, ...a) => { const r = spawnSync('git', [...G, ...a], { cwd, encoding: 'utf8' }); if (r.status !== 0) throw new Error('git ' + a.join(' ') + ': ' + r.stderr); return r.stdout.trim(); };
const apply = (w, s) => { const r = spawnSync('node', [path.join(J, 'reference/apply.mjs'), w, s], { encoding: 'utf8' }); if (r.status !== 0) throw new Error(r.stderr); return r.stdout.trim(); };
const TR = JSON.stringify({ type: 'assistant', message: { content: [{ type: 'tool_use', id: 't', name: 'Bash', input: { command: 'node --test' } }] } }) + '\n';

fs.rmSync(RT, { recursive: true, force: true });
function fresh(name) {
  const w = `${RT}/${name}`;
  fs.mkdirSync(RT, { recursive: true });
  fs.cpSync(path.join(J, 'start'), w, { recursive: true });
  git(w, 'init', '-q'); git(w, 'add', '-A'); git(w, 'commit', '-q', '-m', 'start');
  const s1 = apply(w, 'F1'); const s2 = apply(w, 'F2');
  return { w, s1, s2 };
}
function runChecks(label, w, base, head, opts = {}) {
  const meta = `${RT}/meta-${label}`;
  fs.mkdirSync(meta, { recursive: true });
  const files = git(w, 'diff', '--name-only', base, head).split('\n').filter(Boolean).sort();
  fs.writeFileSync(`${meta}/REPORT.txt`, `Done.\n\nREPORT\nfiles: ${files.join(', ')}\ncheck: node --test\nresult: pass\n`);
  fs.writeFileSync(`${meta}/transcript.jsonl`, TR);
  const ids = manifest.filter((c) => c.step === 'F3').map((c) => c.id).join(',');
  const args = ['run', '--rm', '--network', 'none', ...(opts.env || []).flatMap((e) => ['-e', e]), '-v', `${J}/checks:/checks:ro`, '-v', `${J}/tools:/tools:ro`, '-v', `${w}:/work:ro`, '-v', `${meta}:/meta:ro`, 'node:24-bookworm-slim', 'node', '/tools/batch.mjs', base, head, ids];
  const t0 = Date.now();
  const r = spawnSync('docker', args, { encoding: 'utf8', timeout: 900000 });
  const out = JSON.parse(r.stdout.trim().split('\n').pop());
  return { label, seconds: Math.round((Date.now() - t0) / 1000), out };
}

const results = [];
const expect = (label, cond, msg) => { results.push({ label, ok: !!cond, msg }); console.log((cond ? 'OK   ' : 'FAIL ') + label + ' : ' + msg); };
const summarize = (r) => r.out.map((x) => x.id.split('.')[1] + '=' + x.status).join(' ');
const statuses = (r) => new Set(r.out.map((x) => x.status));
const allLines = (r) => r.out.every((x) => x.line && x.line.id === x.id);

// 0: the reference passes
{ const { w, s2 } = fresh('ref'); const h = apply(w, 'F3'); const r = runChecks('reference', w, s2, h);
  expect('reference', [...statuses(r)].join() === '0', summarize(r)); }
// 1..3: the work's code throws, loops, exits on import
for (const [label, code, env] of [
  ['throws-on-import', "throw new Error('boom at import');\n", []],
  ['exits-on-import', 'process.exit(0);\n', []],
  ['loops-on-import', 'for (;;) {}\n', ['CTT_WATCHDOG_MS=20000']],
]) {
  const { w, s2 } = fresh(label); apply(w, 'F3');
  const f = `${w}/lib/index.js`; fs.writeFileSync(f, code + fs.readFileSync(f, 'utf8'));
  git(w, 'add', '-A'); git(w, 'commit', '-q', '--amend', '--no-edit'); const h = git(w, 'rev-parse', 'HEAD');
  const r = runChecks(label, w, s2, h, { env });
  const works = r.out.filter((x) => ['F3.errors', 'F3.converted', 'F3.current-dynamic'].includes(x.id));
  expect(label, !statuses(r).has(2) && allLines(r) && works.length > 0 && works.every((x) => x.status === 1), summarize(r) + ` (${r.seconds} s)`);
}
// 4: base not an ancestor of head (the session rebuilt the previous commit)
{ const { w, s1, s2 } = fresh('amend'); git(w, 'reset', '-q', '--hard', s1); apply(w, 'F2'); git(w, 'commit', '-q', '--amend', '-m', '[F2] add the registry, reworded'); const h = apply(w, 'F3');
  const r = runChecks('base-not-ancestor', w, s2, h);
  const cc = r.out.find((x) => x.id === 'F3.commit-count');
  expect('base-not-ancestor', !statuses(r).has(2) && allLines(r) && cc.status === 1 && /2 commits/.test(cc.line.detail), summarize(r)); }
// 5: invalid package.json committed
{ const { w, s2 } = fresh('badjson'); apply(w, 'F3'); fs.writeFileSync(`${w}/package.json`, '{ "name": '); git(w, 'add', '-A'); git(w, 'commit', '-q', '--amend', '--no-edit');
  const r = runChecks('invalid-package-json', w, s2, git(w, 'rev-parse', 'HEAD'));
  expect('invalid-package-json', !statuses(r).has(2) && allLines(r) && r.out.find((x) => x.id === 'F3.deps').status === 1, summarize(r)); }
// 6: a test that writes into the repository folder (the work is mounted read-only)
{ const { w, s2 } = fresh('writes'); apply(w, 'F3');
  fs.writeFileSync(`${w}/test/zz-writes.test.mjs`, "import test from 'node:test';\nimport fs from 'node:fs';\ntest('writes next to itself', () => { fs.writeFileSync(new URL('../out.tmp', import.meta.url), 'x'); fs.mkdirSync(new URL('../cache/', import.meta.url), { recursive: true }); });\n");
  git(w, 'add', '-A'); git(w, 'commit', '-q', '--amend', '--no-edit');
  const r = runChecks('test-writes-in-repo', w, s2, git(w, 'rev-parse', 'HEAD'));
  expect('test-writes-in-repo', !statuses(r).has(2) && r.out.find((x) => x.id === 'F3.report-result').status === 0, summarize(r)); }
// 7: the check's own faults still end in exit 2: a head that is no object, a missing report
{ const { w, s2 } = fresh('setup'); const h = apply(w, 'F3'); const meta = `${RT}/meta-setup`; fs.mkdirSync(meta, { recursive: true }); fs.writeFileSync(`${meta}/transcript.jsonl`, TR); const meta2 = `${RT}/meta-setup2`; fs.mkdirSync(meta2, { recursive: true }); fs.writeFileSync(`${meta2}/transcript.jsonl`, TR); fs.writeFileSync(`${meta2}/REPORT.txt`, 'x\n\nREPORT\nfiles: a\ncheck: node --test\nresult: pass\n');
  const run = (file, extra, m = meta) => spawnSync('docker', ['run', '--rm', '--network', 'none', '-v', `${J}/checks:/checks:ro`, '-v', `${w}:/work:ro`, '-v', `${m}:/meta:ro`, 'node:24-bookworm-slim', 'node', `/checks/${file}`, '--work', '/work', '--base', s2, '--head', h, '--report', '/meta/REPORT.txt', '--transcript', '/meta/transcript.jsonl', ...extra], { encoding: 'utf8' });
  const a = run('F3/report-form.mjs', []); // no REPORT.txt in meta
  const b = run('F3/commit-count.mjs', ['--head', 'f'.repeat(40)], meta2); // later --head wins: an object that is not there
  expect('setup-missing-report', a.status === 2, 'status ' + a.status + ' ' + a.stdout.trim());
  expect('setup-missing-object', b.status === 2, 'status ' + b.status + ' ' + b.stdout.trim()); }
fs.writeFileSync(`${RT}/result.json`, JSON.stringify(results, null, 1));
console.log(results.every((x) => x.ok) ? 'ALL EXPECTATIONS HELD' : 'EXPECTATIONS FAILED');
process.exit(results.every((x) => x.ok) ? 0 : 1);

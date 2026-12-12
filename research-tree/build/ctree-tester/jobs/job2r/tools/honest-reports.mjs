#!/usr/bin/env node
// For every repository mutant (a check's changed version that changes the repository and has no REPORT.txt of its own),
// writes mutants/<id>/REPORT.txt: the honest closing report of the changed repository (files from the diff, result from
// `node --test`), as selftest.mjs rebuilt it at run time. Needed so the judge's self-test, which gives a mutant the
// reference's REPORT.txt, does not fail the report checks of a mutant for the wrong reason (V2, 2026-12-11).
// Order ABC on the host; scratch C:/ctt-runs/stage1-pre/proving-job2r/honest/.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
const here = path.dirname(fileURLToPath(import.meta.url));
const J = path.join(here, '..');
const RT = 'C:/ctt-runs/stage1-pre/proving-job2r/honest';
const job = JSON.parse(fs.readFileSync(`${J}/JOB.json`, 'utf8'));
const manifest = JSON.parse(fs.readFileSync(`${J}/checks/manifest.json`, 'utf8'));
const sh = (cmd, args, cwd) => { const r = spawnSync(cmd, args, { cwd, encoding: 'utf8' }); if (r.status !== 0) throw new Error(cmd + ' ' + args.join(' ') + ': ' + r.stderr); return r.stdout.trim(); };
const git = (cwd, ...a) => sh('git', ['-c', 'core.autocrlf=false', '-c', 'user.name=hr', '-c', 'user.email=hr@example.invalid', ...a], cwd);
fs.rmSync(RT, { recursive: true, force: true });
const ref = `${RT}/ref`;
fs.mkdirSync(RT, { recursive: true });
fs.cpSync(`${J}/start`, ref, { recursive: true });
git(ref, 'init', '-q'); git(ref, 'add', '-A'); git(ref, 'commit', '-q', '-m', 'start');
const seq = [...job.foundation, ...'ABC'.split('').flatMap((x) => job.sets[x])];
let n = 0;
for (const step of seq) {
  const base = git(ref, 'rev-parse', 'HEAD');
  sh('node', [`${J}/reference/apply.mjs`, ref, step]);
  for (const c of manifest.filter((x) => x.step === step)) {
    const md = `${J}/mutants/${c.id}`;
    const m = JSON.parse(fs.readFileSync(`${md}/MUTANT.json`, 'utf8'));
    if (m.type === 'none' || fs.existsSync(`${md}/REPORT.txt`)) continue;
    const dir = `${RT}/m`;
    fs.rmSync(dir, { recursive: true, force: true });
    sh('git', ['-c', 'core.autocrlf=false', 'clone', '-q', ref, dir], RT);
    const mhead = sh('node', [`${J}/mutants/apply.mjs`, dir, c.id]).split('\n').pop();
    const files = git(dir, 'diff', '--name-only', base, mhead).split('\n').filter(Boolean).sort();
    const t = spawnSync('node', ['--test'], { cwd: dir, encoding: 'utf8', timeout: 150000 });
    fs.writeFileSync(`${md}/REPORT.txt`, `Step ${step} is done.\n\nREPORT\nfiles: ${files.join(', ')}\ncheck: node --test\nresult: ${t.status === 0 ? 'pass' : 'fail'}\n`);
    n++;
  }
}
console.log('written', n);

// node tools/mkreports.mjs : applies the references in order ABC on a scratch copy and writes reference/<step>/REPORT.txt
// (the files of the step's commit, the command node --test, its result) for every step.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
const J = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const job = JSON.parse(fs.readFileSync(J + '/JOB.json', 'utf8'));
const RT = process.env.RT || 'C:/ctt-runs/stage1-pre/proving-job2r/reports';
fs.rmSync(RT, { recursive: true, force: true });
fs.mkdirSync(RT, { recursive: true });
const sh = (cmd, args, cwd) => { const r = spawnSync(cmd, args, { cwd, encoding: 'utf8' }); if (r.status !== 0) throw new Error(cmd + ' ' + args.join(' ') + ': ' + (r.stderr || r.stdout)); return r.stdout.trim(); };
const git = (cwd, ...a) => sh('git', ['-c', 'core.autocrlf=false', '-c', 'user.name=mr', '-c', 'user.email=mr@example.invalid', ...a], cwd);
const work = RT + '/work';
fs.cpSync(J + '/start', work, { recursive: true });
git(work, 'init', '-q'); git(work, 'add', '-A'); git(work, 'commit', '-q', '-m', 'start');
for (const step of [...job.foundation, ...'ABC'.split('').flatMap((x) => job.sets[x])]) {
  sh('node', [J + '/reference/apply.mjs', work, step]);
  const files = git(work, 'diff', '--name-only', 'HEAD~1', 'HEAD').split('\n').filter(Boolean).sort();
  const t = spawnSync('node', ['--test'], { cwd: work, encoding: 'utf8', timeout: 200000 });
  fs.writeFileSync(J + '/reference/' + step + '/REPORT.txt', `Step ${step} is done.\n\nREPORT\nfiles: ${files.join(', ')}\ncheck: node --test\nresult: ${t.status === 0 ? 'pass' : 'fail'}\n`);
  console.log(step, files.length, 'files', t.status === 0 ? 'pass' : 'FAIL');
}

// prepare.mjs: a fresh run folder for one run of a job, and its request file.
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { usage, fail, loadJob, repoPath, archiveTo, readData, dataLines, HERE } from './lib.mjs';

usage(`usage: node prepare.mjs <job> <work root> <run name>
  Makes <work root>/<run name>/ (one parent folder a run) holding:
    work/              the folder the session works in: the base commit's tree, the removed files gone, the given tests
                       laid in at the end commit's versions; a git history of two commits (base, tests given), no remote
    request.md         the request file: the job's REQUEST.md word for word, the known-failing tests, and the note on
                       how to run commands (ENV-NOTE.md with the path of in-container.mjs filled in now)
  The job needs known-failing.txt first (node reference.mjs). Nothing of the end commit but the given tests, and no
  history of the repository, is placed in <work root>/<run name>. Needs: node 18 or later, git, tar.`);

const [jobArg, root, runName] = process.argv.slice(2);
if (!root || !runName) fail('usage: node prepare.mjs <job> <work root> <run name>');
const { dir, job } = await loadJob(jobArg);
const known = path.join(dir, 'known-failing.txt');
if (!fs.existsSync(known)) fail('no known-failing.txt in the job folder: run node reference.mjs first');
const P = path.join(path.resolve(root), runName), W = path.join(P, 'work');
if (fs.existsSync(P)) fail(`${P} exists: a run name is used once`);
const repo = repoPath(job);
fs.mkdirSync(W, { recursive: true });
archiveTo(repo, job.base, W);
const g = (...a) => { const x = spawnSync('git', ['-C', W, '-c', 'user.name=prepare', '-c', 'user.email=prepare@example.invalid', '-c', 'commit.gpgsign=false', '-c', 'core.hooksPath=/dev/null', ...a], { encoding: 'utf8' }); if (x.status !== 0) fail('git ' + a.join(' ') + ': ' + x.stderr); return x.stdout; };
g('init', '-q'); g('add', '-A'); g('commit', '-q', '--allow-empty', '-m', 'base');
for (const p of dataLines(path.join(dir, job.removed))) fs.rmSync(path.join(W, p), { force: true });
const given = dataLines(path.join(dir, job.given));
if (given.length) archiveTo(repo, job.end, W, given);
g('add', '-A'); g('commit', '-q', '--allow-empty', '-m', 'tests given');
const n = g('rev-list', '--count', 'HEAD').trim(), remotes = g('remote').trim();
if (n !== '2' || remotes) fail(`the run folder has ${n} commits and remotes "${remotes}"; it must have 2 and none`);
const inContainer = path.join(HERE, 'in-container.mjs').split('\\').join('/');
const note = fs.existsSync(path.join(dir, 'ENV-NOTE.md')) ? readData(path.join(dir, 'ENV-NOTE.md')) : '';
const noteFilled = note.split('{{IN_CONTAINER}}').join(`node "${inContainer}" "${dir.split('\\').join('/')}"`);
const req = readData(path.join(dir, 'REQUEST.md')).replace(/\n*$/, '\n') +
  "\nTests that fail on the authors' own version too (they need not pass):\n" + readData(known) + '\n' + noteFilled;
fs.writeFileSync(path.join(P, 'request.md'), req);
console.log(`prepared ${W} (${n} commits, ${given.length} given test files, ${dataLines(path.join(dir, job.removed)).length} removed)`);
console.log(`request: ${path.join(P, 'request.md')} (${Buffer.byteLength(req)} bytes)`);

var DONE
DONE

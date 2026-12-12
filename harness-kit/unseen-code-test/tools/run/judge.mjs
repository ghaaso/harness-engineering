// judge.mjs: does a run folder pass? The given tests at the end commit's versions, the build and tests, network off.
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { usage, fail, loadJob, repoPath, archiveTo, copyFolder, runTests, dataLines, utcNow } from './lib.mjs';

usage(`usage: node judge.mjs <job> <run folder>
  Copies the run folder (without node_modules, .venv, __pycache__, .git) to a temporary folder outside it, lays the
  given tests over it at the end commit's versions, runs the job's build (if any) and tests in the job's image with
  the network off, prints FINISHED, or NOT FINISHED and the failing tests that are not in known-failing.txt, and
  deletes the copy. The verdict is also written to judge-<time>.txt beside the run folder.
  On an untouched run folder it lists the given tests that fail on the base: those are the tests that judge the change.
  Needs: node 18 or later, git, docker, the job's image built, known-failing.txt of the job.`);

const [jobArg, runArg] = process.argv.slice(2);
if (!runArg) fail('usage: node judge.mjs <job> <run folder>');
const { dir, job } = await loadJob(jobArg);
const RUN = path.resolve(runArg);
const known = path.join(dir, 'known-failing.txt');
if (!fs.existsSync(known)) fail('no known-failing.txt in the job folder: run node reference.mjs first');
const repo = repoPath(job);
const stamp = utcNow().replace(/[-:]/g, '').replace(/\.\d+Z$/, 'Z');
const J = fs.mkdtempSync(path.join(os.tmpdir(), `ut-judge-${job.id}-`));
let res, lines;
try {
  copyFolder(RUN, J);
  const given = dataLines(path.join(dir, job.given));
  if (given.length) archiveTo(repo, job.end, J, given);
  res = runTests(job, J, path.join(path.dirname(RUN), `judge-${stamp}`));
} finally { fs.rmSync(J, { recursive: true, force: true }); }
if (!res.ok) lines = [`NOT FINISHED: ${res.note}`];
else {
  const kf = new Set(dataLines(known));
  const bad = res.failing.filter((t) => !kf.has(t));
  lines = bad.length ? ['NOT FINISHED', ...bad] : ['FINISHED'];
  if (res.note) lines.push('note: ' + res.note);
}
const text = lines.join('\n');
console.log(text);
fs.writeFileSync(path.join(path.dirname(RUN), `judge-${stamp}.txt`), text + '\n');
process.exit(lines[0] === 'FINISHED' ? 0 : 1);

var DONE
DONE

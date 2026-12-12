// reference.mjs: run the job's tests on the end commit's own tree, write the list of tests that fail anyway.
import fs from 'node:fs';
import path from 'node:path';
import { usage, fail, loadJob, repoPath, archiveTo, runTests, writeData, dataLines } from './lib.mjs';

usage(`usage: node reference.mjs <job> <work root> [--force]
  Once a job, before its first run. Writes the end commit's tree to <work root>/reference-<job>, runs the job's build
  and tests in the job's image with the network off, writes the failing tests to known-failing.txt in the job folder
  (last line DONE), then removes the tree, so no timed session can find it.
  If known-failing.txt exists already (the anchor's, as measured elsewhere) it is kept and the new list is written to
  known-failing.new.txt with the difference printed; --force overwrites known-failing.txt.
  Needs the job's image built first (node image.mjs <job> --build). Needs: node 18 or later, git, docker.`);

const [jobArg, root, ...flags] = process.argv.slice(2);
if (!root) fail('the work root is missing');
const { dir, job } = await loadJob(jobArg);
const repo = repoPath(job);
const R = path.join(path.resolve(root), `reference-${job.id}`);
if (fs.existsSync(R)) fail(`${R} exists: remove it first`);
fs.mkdirSync(path.resolve(root), { recursive: true });
let res;
try {
  archiveTo(repo, job.end, R);
  res = runTests(job, R, path.join(path.resolve(root), `reference-${job.id}`));
} finally { fs.rmSync(R, { recursive: true, force: true }); }
if (!res.ok) fail(`no result on the end commit's own tree: ${res.note} (the image or the command is wrong; see the logs beside the work root's reference-${job.id} files)`);
if (res.note) console.log('note: ' + res.note);
const known = path.join(dir, 'known-failing.txt');
if (fs.existsSync(known) && !flags.includes('--force')) {
  const out = path.join(dir, 'known-failing.new.txt'); writeData(out, res.failing.join('\n'));
  const old = new Set(dataLines(known)), now = new Set(res.failing);
  const onlyOld = [...old].filter((x) => !now.has(x)), onlyNew = [...now].filter((x) => !old.has(x));
  console.log(`known-failing.txt kept; this run's list (${res.failing.length} tests) is in known-failing.new.txt`);
  console.log(`only in the old list: ${onlyOld.length}${onlyOld.map((x) => '\n  ' + x).join('')}`);
  console.log(`only in the new list: ${onlyNew.length}${onlyNew.map((x) => '\n  ' + x).join('')}`);
} else {
  writeData(known, res.failing.join('\n'));
  console.log(`known-failing.txt: ${res.failing.length} tests fail on the end commit itself`);
}

var DONE
DONE

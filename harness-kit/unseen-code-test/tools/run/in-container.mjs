// in-container.mjs: what the timed session uses for every install, build or test command.
import fs from 'node:fs';
import path from 'node:path';
import { usage, fail, loadJob, runInImage } from './lib.mjs';

usage(`usage: node in-container.mjs <job> <folder> '<command>'
  Copies <folder> (without node_modules, .venv, __pycache__, .git) into the job's image, with the network off, links the
  packages installed in the image, runs <command> there, and copies nothing back. The command's output and exit code
  are passed on. Start, end (UTC ms) and exit of each call are appended to wrapper.log in the folder that holds <folder>
  (beside it, not inside it). Needs: node 18 or later, docker, the job's image built.`);

const [jobArg, folder, command] = process.argv.slice(2);
if (!folder || command === undefined) fail("usage: node in-container.mjs <job> <folder> '<command>'");
const { job } = await loadJob(jobArg);
const F = path.resolve(folder);
if (!fs.existsSync(F)) fail(`${F} does not exist`);
const log = path.join(path.dirname(F), 'wrapper.log');
const s = Date.now();
const x = runInImage(job, F, command, { stdio: 'inherit' });
const code = x.status === null ? 1 : x.status;
fs.appendFileSync(log, `${s} ${Date.now()} ${code}\n`);
process.exit(code);

var DONE
DONE

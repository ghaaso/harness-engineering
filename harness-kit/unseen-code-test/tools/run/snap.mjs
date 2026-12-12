// snap.mjs: a snapshot of a run folder every 60 s, in a git directory of its own inside the log folder.
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { usage, fail, utcNow } from './lib.mjs';

usage(`usage: node snap.mjs <run folder> <log folder>
  Every 60 s until <log folder>/STOP exists, records the run folder's files (without node_modules, .venv, __pycache__)
  as a commit in <log folder>/snap.git, when they changed. The run folder is not touched: its own .git is not used.
  <log folder> must be outside the run folder. Appends "<UTC time> <commit>" to <log folder>/snapshots.log.
  At the stop: a last snapshot and <log folder>/snapshots.bundle. Start it just before the session, in its own terminal.`);

const [runArg, logArg] = process.argv.slice(2);
if (!runArg || !logArg) fail('usage: node snap.mjs <run folder> <log folder>');
const RUN = path.resolve(runArg), LOG = path.resolve(logArg);
if ((LOG + path.sep).startsWith(RUN + path.sep)) fail('the log folder must be outside the run folder');
fs.mkdirSync(LOG, { recursive: true });
const GD = path.join(LOG, 'snap.git');
const git = (a, input) => spawnSync('git', [`--git-dir=${GD}`, `--work-tree=${RUN}`, '-c', 'core.autocrlf=false', '-c', 'core.safecrlf=false', ...a], { encoding: 'utf8', input, maxBuffer: 1 << 28 });
if (!fs.existsSync(GD)) {
  spawnSync('git', ['init', '--bare', '-q', GD]);
  fs.mkdirSync(path.join(GD, 'info'), { recursive: true });
  fs.writeFileSync(path.join(GD, 'info', 'exclude'), 'node_modules/\n.venv/\n__pycache__/\n');
}
fs.rmSync(path.join(LOG, 'STOP'), { force: true });
let lastTree = '', prev = null;
function snap() {
  git(['add', '-A']);
  const t = git(['write-tree']).stdout.trim();
  if (!t || t === lastTree) return;
  const c = git(['-c', 'user.name=snap', '-c', 'user.email=snap@example.invalid', 'commit-tree', t, ...(prev ? ['-p', prev] : [])], utcNow() + '\n').stdout.trim();
  if (!c) return;
  git(['update-ref', 'refs/snap/head', c]);
  fs.appendFileSync(path.join(LOG, 'snapshots.log'), `${utcNow()} ${c}\n`);
  prev = c; lastTree = t;
}
function finish() {
  snap();
  if (prev) git(['bundle', 'create', path.join(LOG, 'snapshots.bundle'), 'refs/snap/head']);
  console.log('snapshots stopped; bundle in ' + LOG);
  process.exit(0);
}
process.on('SIGINT', finish); process.on('SIGTERM', finish);
console.log(`snapshotting ${RUN} every 60 s; create ${path.join(LOG, 'STOP')} to stop`);
while (!fs.existsSync(path.join(LOG, 'STOP'))) {
  snap();
  for (let i = 0; i < 60 && !fs.existsSync(path.join(LOG, 'STOP')); i++) await new Promise((r) => setTimeout(r, 1000));
}
finish();

var DONE
DONE

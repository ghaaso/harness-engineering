// land.mjs: apply one unit's change onto the accepted copy and run the tests that reach it.
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

if (process.argv[2] === undefined || process.argv[2] === '--help') {
  console.log(`usage: node land.mjs <job> <accepted folder> <unit folder> <unit id> '<test command>' [--units UNITS.json] [--from <commit>]
  Lands one unit when its session ends. <accepted folder> is a git copy made by tools/run/prepare.mjs (its work/ folder);
  every landed unit is a commit there. <unit folder> is the unit's own prepared copy. The unit's change is the unit copy's
  diff (committed and not, binary-safe) from <commit> (default: the commit named "tests given"), less UNIT-NOTES.md.
  Steps: write the patch and the file list; list files outside the unit's write set (with --units); apply the patch to
  the accepted copy (3-way); commit; run the test command through tools/run/in-container.mjs on exactly that state, the
  network off. The test command must exit non-zero when a test that reaches the unit fails.
  Result on the last line and in the exit code: LANDED (0), UNDONE: failing test (1; the commit is taken back),
  STOPPED: conflict (2; the accepted copy is left as it was). Logs, in <accepted folder>/../landing/<unit>/: change.patch,
  files.txt, outside.txt, apply.log, tests.log, start.txt, end.txt (UTC; the span is read by clock.mjs).
  Needs node 18 or later, git, docker, the job's image built.`);
  process.exit(0);
}
const a = process.argv.slice(2); const pos = []; const opt = {};
for (let i = 0; i < a.length; i++) { if (a[i].startsWith('--')) opt[a[i].slice(2)] = a[++i]; else pos.push(a[i]); }
const [job, accArg, unitArg, unit, cmd] = pos;
if (!cmd) { console.error('FAULT: five arguments are needed'); process.exit(1); }
const A = path.resolve(accArg), UD = path.resolve(unitArg);
const L = path.join(path.dirname(A), 'landing', unit); fs.mkdirSync(L, { recursive: true });
const g = (dir, args, o = {}) => spawnSync('git', ['-C', dir, '-c', 'user.name=land', '-c', 'user.email=land@example.invalid', '-c', 'commit.gpgsign=false', ...args], { encoding: o.buffer ? undefined : 'utf8', maxBuffer: 1 << 30 });
const now = () => new Date().toISOString();
fs.writeFileSync(path.join(L, 'start.txt'), now() + '\n');
let from = opt.from;
if (!from) { from = g(UD, ['log', '--format=%H', '--grep=^tests given$', '-1']).stdout.trim(); }
if (!from) { console.error('FAULT: no "tests given" commit in the unit folder; give --from <commit>'); process.exit(1); }
g(UD, ['add', '-A']);
const ex = ['--', '.', ':(exclude)UNIT-NOTES.md'];
fs.writeFileSync(path.join(L, 'change.patch'), g(UD, ['diff', '--binary', '--cached', from, ...ex], { buffer: true }).stdout);
const files = g(UD, ['diff', '--cached', '--name-only', from, ...ex]).stdout.split('\n').filter(Boolean);
fs.writeFileSync(path.join(L, 'files.txt'), files.join('\n') + (files.length ? '\n' : ''));
let outside = [];
if (opt.units) {
  const u = JSON.parse(fs.readFileSync(opt.units, 'utf8')).units.find((y) => y.id === unit);
  const re = (u.write_set || []).map((p) => new RegExp('^' + p.replace(/[.+^${}()|[\]\\]/g, '\\$&').replace(/\*\*/g, '\u0000').replace(/\*/g, '[^/]*').replace(/\u0000/g, '.*') + '$'));
  outside = files.filter((f) => !re.some((r) => r.test(f)));
}
fs.writeFileSync(path.join(L, 'outside.txt'), outside.join('\n') + (outside.length ? '\n' : ''));
console.log(`${unit}: ${files.length} files changed, ${outside.length} outside the write set`);
function finish(word, code) { fs.writeFileSync(path.join(L, 'end.txt'), now() + '\n'); console.log(word); process.exit(code); }
if (!files.length) finish('LANDED (nothing to apply)', 0);
const ap = g(A, ['apply', '--binary', '--index', '--3way', path.join(L, 'change.patch')]);
fs.writeFileSync(path.join(L, 'apply.log'), (ap.stdout || '') + (ap.stderr || ''));
if (ap.status !== 0) { g(A, ['reset', '--hard', '-q']); finish('STOPPED: conflict (see apply.log)', 2); }
g(A, ['commit', '-q', '-m', `landed ${unit}`]);
const inC = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', 'run', 'in-container.mjs');
const t = spawnSync('node', [inC, job, A, cmd], { encoding: 'utf8', maxBuffer: 1 << 28 });
fs.writeFileSync(path.join(L, 'tests.log'), (t.stdout || '') + (t.stderr || ''));
if (t.status !== 0) { g(A, ['reset', '--hard', 'HEAD~1', '-q']); finish('UNDONE: failing test (see tests.log)', 1); }
finish('LANDED', 0);

var DONE
DONE

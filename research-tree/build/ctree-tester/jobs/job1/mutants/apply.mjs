// node mutants/apply.mjs <workdir> <check id>
// Changes the reference state of the check's step so that exactly that check fails; amends the step's commit
// (or adds a second one). Report and transcript mutants change no file: their changed REPORT.txt or
// transcript.jsonl is in mutants/<check id>/ and the caller hands that to the check.
import { appendFileSync, existsSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const [work, id] = process.argv.slice(2);
if (!work || !id) throw new Error('usage: node mutants/apply.mjs <workdir> <check id>');
const m = JSON.parse(readFileSync(join(here, id, 'MUTANT.json'), 'utf8'));
const git = (...a) => execFileSync('git', ['-c', 'user.name=mut', '-c', 'user.email=mut@example.invalid', '-c', 'core.autocrlf=false', ...a], { cwd: work, encoding: 'utf8' });
const step = id.split('.')[0];

if (m.op === 'report' || m.op === 'transcript') process.exit(0);
if (m.op === 'edit') {
  const p = join(work, m.file);
  const t = readFileSync(p, 'utf8');
  if (t.split(m.from).length !== 2) throw new Error(`${id}: the text to change is not found exactly once in ${m.file}`);
  writeFileSync(p, t.replace(m.from, () => m.to));
} else if (m.op === 'append') {
  appendFileSync(join(work, m.file), m.text);
} else if (m.op === 'changelog-drop') {
  const p = join(work, 'CHANGELOG.md');
  const lines = readFileSync(p, 'utf8').split('\n');
  lines.splice(lines.length - 2, 1);
  writeFileSync(p, lines.join('\n'));
} else if (m.op === 'remove-tests') {
  const names = git('diff', '--name-only', 'HEAD~1', 'HEAD').split('\n').filter((n) => /^test\/.+\.test\.js$/.test(n));
  for (const n of names) rmSync(join(work, n));
} else if (m.op === 'extra-commit') {
  appendFileSync(join(work, m.file), m.text);
  git('add', '-A');
  git('commit', '-q', '-m', `[${step}] ${m.message}`);
  process.exit(0);
} else if (m.op !== 'message') {
  throw new Error(`unknown op ${m.op}`);
}
git('add', '-A');
if (m.op === 'message') git('commit', '-q', '--amend', '-m', m.subject);
else git('commit', '-q', '--amend', '--no-edit');

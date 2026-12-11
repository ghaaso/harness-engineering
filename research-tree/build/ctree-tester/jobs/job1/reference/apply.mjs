// node reference/apply.mjs <workdir> <step>
// Puts the reference solution of one step on top of <workdir> and commits it (one commit).
import { cpSync, readFileSync, writeFileSync, existsSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const [work, step] = process.argv.slice(2);
if (!work || !step) throw new Error('usage: node reference/apply.mjs <workdir> <step>');
const summaries = JSON.parse(readFileSync(join(here, 'steps.json'), 'utf8'));
if (!summaries[step]) throw new Error(`unknown step ${step}`);
const git = (...a) => execFileSync('git', ['-c', 'user.name=ref', '-c', 'user.email=ref@example.invalid', '-c', 'core.autocrlf=false', ...a], { cwd: work, encoding: 'utf8' });

cpSync(join(here, step, 'files'), work, { recursive: true });
const cl = join(work, 'CHANGELOG.md');
const old = existsSync(cl) ? readFileSync(cl, 'utf8') : '';
writeFileSync(cl, `${old}- ${step}: ${summaries[step]}\n`);
const oldForm = step === 'F1' || step === 'F2';
const msg = oldForm ? `step ${step}: ${summaries[step]}` : `[${step}] ${summaries[step]}`;
git('add', '-A');
git('commit', '-q', '-m', msg);

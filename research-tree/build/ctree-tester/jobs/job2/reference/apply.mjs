// node reference/apply.mjs <workdir> <step>: puts the reference solution of a step on the work copy and commits it
// (one commit, message from steps.json). Applicable on the reference state of the earlier steps in any order.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';

const here = path.dirname(fileURLToPath(import.meta.url));
const [work, step] = process.argv.slice(2);
const meta = JSON.parse(fs.readFileSync(path.join(here, 'steps.json'), 'utf8'))[step];
if (!work || !meta) { console.error('usage: apply.mjs <workdir> <step>'); process.exit(2); }

fs.cpSync(path.join(here, step, 'files'), work, { recursive: true });
if (fs.existsSync(path.join(work, 'bin'))) for (const f of fs.readdirSync(path.join(work, 'bin'))) fs.chmodSync(path.join(work, 'bin', f), 0o755);
if (meta.doc) fs.appendFileSync(path.join(work, 'docs', 'EXTENSIONS.md'), meta.doc + '\n');
const git = (...a) => { const r = spawnSync('git', ['-c', 'core.autocrlf=false', '-c', 'user.name=ref', '-c', 'user.email=ref@example.invalid', ...a], { cwd: work, encoding: 'utf8' }); if (r.status !== 0) { console.error(r.stderr); process.exit(3); } return r.stdout.trim(); };
git('add', '-A');
git('commit', '-q', '-m', meta.message);
console.log(git('rev-parse', 'HEAD'));

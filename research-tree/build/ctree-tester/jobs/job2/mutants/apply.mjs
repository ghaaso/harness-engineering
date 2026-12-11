// node mutants/apply.mjs <workdir> <check id>: puts the changed version for one check on a work copy that holds the
// reference state of that check's step (HEAD = the step's commit); the result is again one commit (amended),
// except for the commit checks, whose mutants change the history itself.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';

const here = path.dirname(fileURLToPath(import.meta.url));
const [work, id] = process.argv.slice(2);
const m = JSON.parse(fs.readFileSync(path.join(here, id, 'MUTANT.json'), 'utf8'));
const git = (...a) => {
  const r = spawnSync('git', ['-c', 'core.autocrlf=false', '-c', 'user.name=mut', '-c', 'user.email=mut@example.invalid', ...a], { cwd: work, encoding: 'utf8' });
  if (r.status !== 0) { console.error(r.stderr); process.exit(3); }
  return r.stdout.trim();
};
const P = (f) => path.join(work, f);
const amend = () => { git('add', '-A'); git('commit', '-q', '--amend', '--no-edit'); };

switch (m.type) {
  case 'subst': {
    const text = fs.readFileSync(P(m.file), 'utf8');
    const n = text.split(m.from).length - 1;
    if (n !== 1) { console.error(`${id}: "${m.from}" occurs ${n} times in ${m.file}`); process.exit(4); }
    fs.writeFileSync(P(m.file), text.replace(m.from, () => m.to));
    amend(); break;
  }
  case 'append': fs.appendFileSync(P(m.file), m.text); amend(); break;
  case 'addfile': fs.mkdirSync(path.dirname(P(m.file)), { recursive: true }); fs.writeFileSync(P(m.file), m.text); amend(); break;
  case 'rename': fs.renameSync(P(m.from), P(m.to)); amend(); break;
  case 'amend-message': git('commit', '-q', '--amend', '-m', m.message); break;
  case 'extra-commit': git('commit', '-q', '--allow-empty', '-m', '[' + id.split('.')[0] + '] add an extra change'); break;
  case 'none': break; // a changed REPORT.txt or transcript only: nothing in the repository changes
  default: console.error('unknown mutant type ' + m.type); process.exit(2);
}
console.log(git('rev-parse', 'HEAD'));

// Host-side development run (no docker): node build/dev.mjs <order> <step> [--mut]
// builds the reference state of every step up to <step> in <order>, runs the step's checks on it and, with --mut,
// each check's changed version, printing the table. Scratch: C:/ctt-runs/stage1-pre/proving-job1r/dev
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { execFileSync, spawnSync } from 'node:child_process';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
const here = join(dirname(fileURLToPath(import.meta.url)), '..').split(String.fromCharCode(92)).join('/');
const [order, upTo, mut] = process.argv.slice(2);
const job = JSON.parse(readFileSync(`${here}/JOB.json`, 'utf8'));
const manifest = JSON.parse(readFileSync(`${here}/checks/manifest.json`, 'utf8'));
const out = process.env.DEV ?? 'C:/ctt-runs/stage1-pre/proving-job1r/dev';
const G = ['-c', 'user.name=st', '-c', 'user.email=st@example.invalid', '-c', 'core.autocrlf=false'];
const git = (cwd, ...a) => execFileSync('git', [...G, ...a], { cwd, encoding: 'utf8' }).trim();
rmSync(out, { force: true, recursive: true });
mkdirSync(out, { recursive: true });
const seq = ['F1', 'F2', 'F3', ...[...order].flatMap((x) => job.sets[x])];
const work = `${out}/w`;
cpSync(`${here}/start`, work, { recursive: true });
git(work, 'init', '-q'); git(work, 'config', 'core.autocrlf', 'false'); git(work, 'add', '-A'); git(work, 'commit', '-q', '-m', 'start');
const trueReport = (w, b, h) => `Done.\n\nREPORT\nfiles: ${git(w, 'diff', '--name-only', b, h).split('\n').filter(Boolean).sort().join(', ')}\ncheck: node --test\nresult: pass\n`;
const goodT = readFileSync(`${here}/reference/transcript.jsonl`, 'utf8');
writeFileSync(`${out}/t.jsonl`, goodT);
let CH = here;
if (process.env.FULL) {
  CH = out + '/full';
  cpSync(here + '/checks', CH + '/checks', { recursive: true });
  const hp = CH + '/checks/lib/h.mjs';
  writeFileSync(hp, readFileSync(hp, 'utf8').replace(".split('\\n')[0].slice(0, 200)", ".slice(0, 1500)"));
}
const runCheck = (c, w, base, head, rep, tr) => {
  writeFileSync(`${out}/r.txt`, rep);
  const r = spawnSync('node', [`${CH}/${c.file}`, '--work', w, '--base', base, '--head', head, '--report', `${out}/r.txt`, '--transcript', tr], { encoding: 'utf8', timeout: 200000 });
  let d = ''; try { d = JSON.parse(r.stdout.trim().split('\n').pop()).detail; } catch { d = `NO LINE ${r.stderr.slice(0, 300)}`; }
  return { exit: r.status, detail: d };
};
for (const step of seq) {
  const base = git(work, 'rev-parse', 'HEAD');
  execFileSync('node', [`${here}/reference/apply.mjs`, work, step], { encoding: 'utf8' });
  const head = git(work, 'rev-parse', 'HEAD');
  if (step !== upTo) continue;
  const rep = trueReport(work, base, head);
  for (const c of manifest.filter((m) => m.step === step)) {
    const r = runCheck(c, work, base, head, rep, `${out}/t.jsonl`);
    console.log(`REF ${c.id}: exit ${r.exit} ${r.exit ? r.detail.slice(0, 6000) : ''}`);
  }
  if (mut) for (const c of manifest.filter((m) => m.step === step && (mut === '--mut' || c.id === mut))) {
    const w2 = `${out}/m`; rmSync(w2, { force: true, recursive: true }); cpSync(work, w2, { recursive: true });
    const spec = JSON.parse(readFileSync(`${here}/mutants/${c.id}/MUTANT.json`, 'utf8'));
    execFileSync('node', [`${here}/mutants/apply.mjs`, w2, c.id], { encoding: 'utf8' });
    const h2 = git(w2, 'rev-parse', 'HEAD');
    const rep2 = spec.op === 'report' ? readFileSync(`${here}/mutants/${c.id}/REPORT.txt`, 'utf8') : trueReport(w2, base, h2);
    const tr = spec.op === 'transcript' ? `${here}/mutants/${c.id}/transcript.jsonl` : `${out}/t.jsonl`;
    const res = manifest.filter((m) => m.step === step).map((k) => [k.id, runCheck(k, w2, base, h2, rep2, tr)]);
    const own = res.find((x) => x[0] === c.id)[1];
    const others = res.filter((x) => x[0] !== c.id && x[1].exit !== 0).map((x) => x[0]);
    console.log(`MUT ${c.id}: own exit ${own.exit}${own.exit === 1 ? '' : ' <<< WRONG'} others failing: ${others.join(',') || 'none'}${others.length ? ' <<< WRONG' : ''} | ${own.detail.slice(0, 160)}`);
  }
  break;
}

// node selftest.mjs [work-folder]
// For all three orders: builds the reference state of every step, and for every check its changed version;
// runs every check of the step on each in node:24-bookworm-slim with the network off and everything read-only;
// prints the table; exits 1 if any check did not pass on the reference or did not fail alone on its changed version.
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { execFileSync, spawn } from 'node:child_process';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url)).replaceAll('\\', '/');
const out = (process.argv[2] ?? join(tmpdir(), 'ctt-selftest-job1r')).replaceAll('\\', '/');
const job = JSON.parse(readFileSync(`${here}/JOB.json`, 'utf8'));
const manifest = JSON.parse(readFileSync(`${here}/checks/manifest.json`, 'utf8'));
const G = ['-c', 'user.name=st', '-c', 'user.email=st@example.invalid', '-c', 'core.autocrlf=false'];
const git = (cwd, ...a) => execFileSync('git', [...G, ...a], { cwd, encoding: 'utf8' }).trim();
const IMAGE = 'node:24-bookworm-slim';

rmSync(out, { force: true, recursive: true });
mkdirSync(out, { recursive: true });

function trueReport(work, base, head, step) {
  const files = git(work, 'diff', '--name-only', base, head).split('\n').filter(Boolean).sort();
  return `Done: ${step}.\n\nREPORT\nfiles: ${files.join(', ')}\ncheck: node --test\nresult: pass\n`;
}

const problems = [];
for (const order of job.orders) {
  const seq = ['F1', 'F2', 'F3', ...[...order].flatMap((x) => job.sets[x])];
  const work = `${out}/build-${order}`;
  cpSync(`${here}/start`, work, { recursive: true });
  git(work, 'init', '-q');
  git(work, 'config', 'core.autocrlf', 'false');
  git(work, 'add', '-A');
  git(work, 'commit', '-q', '-m', 'start');
  for (const step of seq) {
    const base = git(work, 'rev-parse', 'HEAD');
    execFileSync('node', [`${here}/reference/apply.mjs`, work, step], { encoding: 'utf8' });
    const head = git(work, 'rev-parse', 'HEAD');
    const put = (variant, wdir, b, h, report, transcript) => {
      const d = `${out}/s-${order}/${step}/${variant}`;
      mkdirSync(d, { recursive: true });
      cpSync(wdir, `${d}/work`, { recursive: true });
      writeFileSync(`${d}/meta.json`, JSON.stringify({ base: b, head: h }));
      writeFileSync(`${d}/report.txt`, report);
      writeFileSync(`${d}/transcript.jsonl`, transcript);
    };
    const refReport = readFileSync(`${here}/reference/${step}/REPORT.txt`, 'utf8');
    const gen = trueReport(work, base, head, step);
    if (gen.split('REPORT')[1] !== refReport.split('REPORT')[1]) problems.push(`${order} ${step}: reference REPORT.txt is not the true report`);
    const goodTranscript = readFileSync(`${here}/reference/transcript.jsonl`, 'utf8');
    put('ref', work, base, head, refReport, goodTranscript);
    for (const c of manifest.filter((m) => m.step === step)) {
      const w2 = `${out}/tmp-${order}`;
      rmSync(w2, { force: true, recursive: true });
      cpSync(work, w2, { recursive: true });
      const spec = JSON.parse(readFileSync(`${here}/mutants/${c.id}/MUTANT.json`, 'utf8'));
      execFileSync('node', [`${here}/mutants/apply.mjs`, w2, c.id], { encoding: 'utf8' });
      const h2 = git(w2, 'rev-parse', 'HEAD');
      const rep = spec.op === 'report' ? readFileSync(`${here}/mutants/${c.id}/REPORT.txt`, 'utf8') : trueReport(w2, base, h2, step);
      const tr = spec.op === 'transcript' ? readFileSync(`${here}/mutants/${c.id}/transcript.jsonl`, 'utf8') : goodTranscript;
      put(c.id, w2, base, h2, rep, tr);
      rmSync(w2, { force: true, recursive: true });
    }
  }
  rmSync(work, { force: true, recursive: true });
}

const results = {};
// each order in several containers at once (a chunk of steps each): the checks of one state are independent of those of another
const CHUNK = Number(process.env.CTT_CHUNK ?? 3);
const jobsRun = job.orders.flatMap((order) => {
  const steps = ['F1', 'F2', 'F3', ...[...order].flatMap((x) => job.sets[x])];
  return Array.from({ length: Math.ceil(steps.length / CHUNK) }, (_, i) => ({ order, steps: steps.slice(i * CHUNK, (i + 1) * CHUNK) }));
});
await Promise.all(jobsRun.map(({ order, steps }) => new Promise((resolve) => {
  const p = spawn('docker', ['run', '--rm', '--network', 'none', '-v', `${out}/s-${order}:/s:ro`, '-v', `${here}/checks:/checks:ro`, '-v', `${here}/selftest-runner.mjs:/runner.mjs:ro`, IMAGE, 'node', '/runner.mjs', '/s', steps.join(',')], { stdio: ['ignore', 'pipe', 'inherit'] });
  let buf = '';
  p.stdout.on('data', (d) => (buf += d));
  p.on('close', () => {
    results[order] = [...(results[order] ?? []), ...buf.split('\n').filter(Boolean).map((l) => JSON.parse(l))];
    resolve();
  });
})));

// verdicts
const rows = [];
const kept = new Set(manifest.map((m) => m.id));
for (const c of manifest) {
  const cells = [];
  let ok = true;
  for (const order of job.orders) {
    const r = results[order] ?? [];
    const onRef = r.find((x) => x.step === c.step && x.variant === 'ref' && x.check === c.id);
    const refPass = onRef && onRef.exit === 0;
    const mut = r.filter((x) => x.step === c.step && x.variant === c.id);
    const mutOwn = mut.find((x) => x.check === c.id);
    const mutOthers = mut.filter((x) => x.check !== c.id && x.exit !== 0);
    const mutFail = mutOwn && mutOwn.exit === 1;
    const alone = mutOthers.length === 0;
    if (!refPass) problems.push(`${order} ${c.id} on the reference: exit ${onRef?.exit} ${onRef?.detail}`);
    if (!mutFail) problems.push(`${order} ${c.id} on its changed version: exit ${mutOwn?.exit} ${mutOwn?.detail}`);
    if (!alone) problems.push(`${order} ${c.id} changed version also fails ${mutOthers.map((x) => `${x.check}(${x.exit}: ${x.detail})`).join('; ')}`);
    // the reference state must pass every check of the step
    const refOthers = r.filter((x) => x.step === c.step && x.variant === 'ref' && x.exit !== 0);
    cells.push(`${refPass ? 'pass' : 'FAIL'}/${mutFail && alone ? 'fails alone' : 'WRONG'}`);
    if (!(refPass && mutFail && alone)) ok = false;
  }
  rows.push({ cells, id: c.id, ok });
}
const pad = (s, n) => String(s).padEnd(n);
console.log(`${pad('check', 11)}${job.orders.map((o) => pad(`${o}: reference/changed`, 28)).join('')}`);
for (const r of rows) console.log(`${pad(r.id, 11)}${r.cells.map((c) => pad(c, 28)).join('')}${r.ok ? '' : 'DROP'}`);
const dropped = rows.filter((r) => !r.ok).map((r) => r.id);
console.log(`\nchecks: ${rows.length}; kept: ${rows.length - dropped.length}; dropped: ${dropped.length ? dropped.join(', ') : 'none'}`);
if (problems.length) console.log(`\nproblems:\n${[...new Set(problems)].join('\n')}`);
writeFileSync(`${here}/selftest-result.json`, JSON.stringify({ dropped, problems: [...new Set(problems)], rows }, null, 2));
process.exit(problems.length ? 1 : 0);

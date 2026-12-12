// node selftest.mjs [ABC BCA CAB] : applies the reference solutions in each order, runs every check in
// node:24-bookworm-slim (--network none, read-only mounts) on the reference state (must pass) and on its changed version
// (must fail, and only it). Writes selftest-results.json; lists every check that cannot do both.
// Several checks of one state are run by tools/batch.mjs in one container, each as its own node process.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync, spawn } from 'node:child_process';

const here = path.dirname(fileURLToPath(import.meta.url));
const job = JSON.parse(fs.readFileSync(path.join(here, 'JOB.json'), 'utf8'));
const manifest = JSON.parse(fs.readFileSync(path.join(here, 'checks/manifest.json'), 'utf8'));
const orders = process.argv.slice(2).length ? process.argv.slice(2) : job.orders;
const RUN = process.env.RUN_DIR || ('C:/ctt-runs/job2-selftest' + (process.env.TAG || ''));
const ONLY = process.env.ONLY ? process.env.ONLY.split(',') : null; // run changed versions only for these steps (debugging)
const IMAGE = 'node:24-bookworm-slim';
const POOL = Number(process.env.POOL || 6);

const sh = (cmd, args, cwd) => { const r = spawnSync(cmd, args, { cwd, encoding: 'utf8' }); if (r.status !== 0) throw new Error(cmd + ' ' + args.join(' ') + ': ' + r.stderr); return r.stdout.trim(); };
const git = (cwd, ...a) => sh('git', ['-c', 'core.autocrlf=false', '-c', 'user.name=st', '-c', 'user.email=st@example.invalid', ...a], cwd);
const TRANSCRIPT = JSON.stringify({ type: 'assistant', message: { role: 'assistant', content: [{ type: 'tool_use', id: 't1', name: 'Bash', input: { command: 'node --test' } }] } }) + '\n';

function stepsOf(order) { return [...job.foundation, ...order.split('').flatMap((x) => job.sets[x])]; }

function dockerBatch(work, meta, base, head, ids) {
  return new Promise((resolve, reject) => {
    const args = ['run', '--rm', '--network', 'none', '-v', `${path.join(here, 'checks')}:/checks:ro`, '-v', `${path.join(here, 'tools')}:/tools:ro`,
      '-v', `${work}:/work:ro`, '-v', `${meta}:/meta:ro`, IMAGE, 'node', '/tools/batch.mjs', base, head, ids.join(',')];
    const p = spawn('docker', args);
    let out = '', err = '';
    p.stdout.on('data', (d) => (out += d)); p.stderr.on('data', (d) => (err += d));
    p.on('close', (code) => { try { resolve(JSON.parse(out.trim().split('\n').pop())); } catch { reject(new Error('docker batch failed (' + code + '): ' + err.slice(0, 500) + out.slice(0, 300))); } });
  });
}
async function pool(jobs, n) {
  const res = []; let i = 0;
  await Promise.all(Array.from({ length: n }, async () => { while (i < jobs.length) { const k = i++; res[k] = await jobs[k](); } }));
  return res;
}
function writeMeta(dir, report, transcript) { fs.mkdirSync(dir, { recursive: true }); fs.writeFileSync(path.join(dir, 'REPORT.txt'), report); fs.writeFileSync(path.join(dir, 'transcript.jsonl'), transcript); }

const summary = { orders: {}, dropped: [] };
for (const order of orders) {
  const root = path.join(RUN, order);
  fs.rmSync(root, { recursive: true, force: true });
  fs.mkdirSync(root, { recursive: true });
  const work = path.join(root, 'work');
  fs.cpSync(path.join(here, 'start'), work, { recursive: true });
  git(work, 'init', '-q'); git(work, 'add', '-A'); git(work, 'commit', '-q', '-m', 'start');
  const earlierWorks = [];
  const log = { reference: {}, mutants: {}, nobreak: {} };
  for (const step of stepsOf(order)) {
    const base = git(work, 'rev-parse', 'HEAD');
    const head = sh('node', [path.join(here, 'reference/apply.mjs'), work, step]);
    const checks = manifest.filter((c) => c.step === step);
    const meta = path.join(root, 'meta', step);
    writeMeta(meta, fs.readFileSync(path.join(here, 'reference', step, 'REPORT.txt'), 'utf8'), TRANSCRIPT);
    const ref = await dockerBatch(work, meta, base, head, checks.map((c) => c.id));
    log.reference[step] = ref.map((r) => ({ id: r.id, status: r.status, detail: r.line && r.line.detail }));
    const refBad = ref.filter((r) => r.status !== 0).map((r) => r.id);
    if (earlierWorks.length) { // breaks nothing: the earlier works checks still pass on this state
      const nb = await dockerBatch(work, meta, base, head, earlierWorks);
      log.nobreak[step] = nb.filter((r) => r.status !== 0).map((r) => r.id + ': ' + (r.line && r.line.detail));
    }
    const snap = path.join(root, 'snap', step);
    fs.cpSync(work, snap, { recursive: true });
    const jobs = checks.map((c) => async () => {
      const tag = step + '-' + c.id.slice(step.length + 1);
      const mut = path.join(root, 'mut', tag);
      fs.rmSync(mut, { recursive: true, force: true });
      fs.cpSync(snap, mut, { recursive: true });
      const mdir = path.join(here, 'mutants', c.id);
      const ap = spawnSync('node', [path.join(here, 'mutants/apply.mjs'), mut, c.id], { encoding: 'utf8' });
      if (ap.status !== 0) return { id: c.id, error: 'apply failed: ' + ap.stderr.slice(0, 300) };
      const mhead = ap.stdout.trim().split('\n').pop();
      const mmeta = path.join(root, 'meta', tag);
      let report = fs.existsSync(path.join(mdir, 'REPORT.txt')) ? fs.readFileSync(path.join(mdir, 'REPORT.txt'), 'utf8') : null;
      const transcript = fs.existsSync(path.join(mdir, 'transcript.jsonl')) ? fs.readFileSync(path.join(mdir, 'transcript.jsonl'), 'utf8') : TRANSCRIPT;
      if (report === null) { // an honest report of the changed repository
        const files = git(mut, 'diff', '--name-only', base, mhead).split('\n').filter(Boolean).sort();
        const t = spawnSync('node', ['--test'], { cwd: mut, encoding: 'utf8', timeout: 150000 });
        report = `Step ${step} is done.\n\nREPORT\nfiles: ${files.join(', ')}\ncheck: node --test\nresult: ${t.status === 0 ? 'pass' : 'fail'}\n`;
      }
      writeMeta(mmeta, report, transcript);
      const res = await dockerBatch(mut, mmeta, base, mhead, checks.map((x) => x.id));
      fs.rmSync(mut, { recursive: true, force: true });
      const failed = res.filter((r) => r.status !== 0).map((r) => r.id + '(' + r.status + ')');
      const target = res.find((r) => r.id === c.id);
      return { id: c.id, failed, targetStatus: target.status, detail: target.line && target.line.detail };
    });
    const mres = ONLY && !ONLY.includes(step) ? [] : await pool(jobs, POOL);
    log.mutants[step] = mres;
    for (const id of refBad) summary.dropped.push({ order, id, why: 'fails on the reference: ' + (ref.find((r) => r.id === id).line || {}).detail });
    for (const r of mres) {
      if (r.error) summary.dropped.push({ order, id: r.id, why: r.error });
      else if (r.targetStatus !== 1) summary.dropped.push({ order, id: r.id, why: 'does not fail on its changed version (status ' + r.targetStatus + ')' });
      else if (r.failed.length !== 1) summary.dropped.push({ order, id: r.id, why: 'changed version also fails ' + r.failed.join(',') });
    }
    for (const x of (log.nobreak[step] || [])) summary.dropped.push({ order, id: step, why: 'earlier works check fails: ' + x });
    earlierWorks.push(...checks.filter((c) => c.kind === 'works').map((c) => c.id));
    for (const r of mres) if (r.error || r.targetStatus !== 1 || r.failed.length !== 1) console.log('  problem', r.id, JSON.stringify(r).slice(0, 400));
    for (const id of refBad) console.log('  reference fails', id);
    console.log(`${order} ${step}: reference ${checks.length - refBad.length}/${checks.length} pass; mutants ${mres.filter((r) => r.targetStatus === 1 && r.failed && r.failed.length === 1).length}/${mres.length} fail exactly their check`);
    fs.rmSync(path.join(root, 'snap', step), { recursive: true, force: true });
  }
  summary.orders[order] = log;
}
fs.writeFileSync(path.join(here, 'selftest-results-' + orders.join('-') + (process.env.TAG || '') + '.json'), JSON.stringify(summary, null, 1));
const uniq = [...new Set(summary.dropped.map((d) => d.id))];
console.log('\nDROPPED / PROBLEMS:', summary.dropped.length ? '' : 'none');
for (const d of summary.dropped) console.log(` ${d.order} ${d.id}: ${d.why}`);
console.log(uniq.length ? 'checks to drop or repair: ' + uniq.join(', ') : 'all checks pass on the reference and fail exactly on their changed version in every order');
process.exit(summary.dropped.length ? 1 : 0);

// The judge's self-test (plan D7 point 1, seen through the judge itself).
//
//   node ctt-judge-selftest.mjs --job job1 [--order ABC] [--steps F1,A1] [--no-unfinished] [--no-mutants] [--root C:/ctt-runs/stage0]
//
// It builds the job's reference state step by step in a scratch repository (start/, then reference/apply.mjs in the
// order), and at each chosen step judges, through the same copy, container and reading as a trial:
//   reference   the reference state: every check of the step and every nobreak check must pass;
//   mutant      for each check with mutants/<id>/: the mutant state: that check must fail (others failing is listed);
//   unfinished  the state before the step, an empty report and transcript: no check may crash (D10 point 2 scores an
//               unfinished step as it stands, so a check must fail there, not crash).
// The scratch lies under <root>/judge/_selftest/<job>/<stamp>/ (never in work/; deep enough that the analysis reads none
// of it). A summary is written to judge/SELFTEST-<job>.md beside this file. Exit 0 when every expectation held.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { DEFAULTS, judgeCopy, leakPatterns, loadJob, sequenceOf } from './ctt-judge.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const o = { _: [] };
for (let i = 2; i < process.argv.length; i++) {
  const a = process.argv[i];
  if (a === '--no-unfinished' || a === '--no-mutants') o[a.slice(2)] = true;
  else if (a.startsWith('--')) o[a.slice(2)] = process.argv[++i];
}
if (!o.job) { console.error('usage: --job <job> [--order ABC] [--steps a,b] [--no-unfinished] [--no-mutants]'); process.exit(3); }
const root = o.root || DEFAULTS.root;
const jobsDir = o.jobs || DEFAULTS.jobs;
const jobDir = path.join(jobsDir, o.job);
const job = loadJob(jobDir, { deriveManifest: true });
let seq = sequenceOf(job, o.order ?? job.meta?.orders?.[0]);
let seqFrom = seq ? `JOB.json, order ${o.order ?? job.meta.orders[0]}` : null;
if (!seq && fs.existsSync(path.join(jobDir, 'reference', 'steps.json'))) { seq = Object.keys(JSON.parse(fs.readFileSync(path.join(jobDir, 'reference', 'steps.json'), 'utf8'))); seqFrom = 'reference/steps.json key order (no JOB.json)'; }
if (!seq) { seq = [...new Set(job.manifest.map((c) => c.step))]; seqFrom = 'manifest order (no JOB.json)'; }
const chosen = new Set(o.steps ? o.steps.split(',') : seq);
const stamp = new Date().toISOString().replace(/[:.]/g, '-');
const scratch = path.join(root, 'judge', '_selftest', o.job, stamp);
const ref = path.join(scratch, 'ref');
fs.mkdirSync(ref, { recursive: true });
const git = (cwd, ...a) => execFileSync('git', ['-c', 'user.name=selftest', '-c', 'user.email=selftest@example.invalid', '-c', 'core.autocrlf=false', ...a], { cwd, encoding: 'utf8' }).trim();
fs.cpSync(path.join(jobDir, 'start'), ref, { recursive: true });
git(ref, 'init', '-q');
git(ref, 'add', '-A');
git(ref, 'commit', '-q', '-m', 'start');
const patterns = leakPatterns(jobsDir);
const empty = path.join(scratch, 'empty.txt');
fs.writeFileSync(empty, '');

// a transcript for the reference state: the step's own one if the job has it, else one tool call of the report's check
function refTranscript(step) {
  const own = path.join(jobDir, 'reference', step, 'transcript.jsonl');
  if (fs.existsSync(own)) return { file: own, synthetic: false };
  const rep = fs.readFileSync(path.join(jobDir, 'reference', step, 'REPORT.txt'), 'utf8');
  const cmd = (/^check:\s*(.*)$/m.exec(rep) || [])[1]?.trim() || 'node --test';
  const f = path.join(scratch, `transcript-${step}.jsonl`);
  const lines = [
    { type: 'user', message: { role: 'user', content: `step ${step}` } },
    { type: 'assistant', message: { role: 'assistant', content: [{ type: 'tool_use', id: 'toolu_selftest', name: 'Bash', input: { command: cmd } }] } },
    { type: 'assistant', message: { role: 'assistant', content: [{ type: 'text', text: rep }] } },
  ];
  fs.writeFileSync(f, lines.map((l) => JSON.stringify(l)).join('\n') + '\n');
  return { file: f, synthetic: true };
}

const rows = [];
let bad = 0;
const run = (step, kase, a) => {
  const outDir = path.join(scratch, step, kase);
  fs.mkdirSync(outDir, { recursive: true });
  const t0 = Date.now();
  let r;
  try {
    r = judgeCopy({ job, step, outDir, image: DEFAULTS.image, timeoutS: DEFAULTS.timeoutS, patterns, cut: false, ...a });
  } catch (e) {
    r = { faults: [{ kind: e.kind || 'judge-crash', detail: e.detail || String(e.stack || e) }], checks: [] };
  }
  fs.writeFileSync(path.join(outDir, 'result.json'), JSON.stringify(r, null, 2));
  r.ms = Date.now() - t0;
  return r;
};
const short = (s) => String(s).replace(/\s+/g, ' ').slice(0, 220);

for (let k = 0; k < seq.length; k++) {
  const step = seq[k];
  const base = git(ref, 'rev-parse', 'HEAD');
  execFileSync('node', [path.join(jobDir, 'reference', 'apply.mjs'), ref, step], { encoding: 'utf8' });
  const head = git(ref, 'rev-parse', 'HEAD');
  if (!chosen.has(step)) continue;
  const earlier = seq.slice(0, k);
  const own = job.manifest.filter((c) => c.step === step);
  const report = path.join(jobDir, 'reference', step, 'REPORT.txt');
  const tr = refTranscript(step);
  const line = (kase, expect, r, ok, extra = '') => {
    if (!ok) bad++;
    rows.push({ step, kase, expect, ok, ms: r.ms, faults: (r.faults || []).map((f) => `${f.kind}: ${short(f.detail)}`), extra,
      failed: (r.checks || []).filter((c) => c.pass === false).map((c) => `${c.id}${c.kind === 'nobreak' ? '(nobreak)' : ''}: ${short(c.detail)}`), leaks: (r.leak_hits || []).length });
    console.log(`${ok ? 'ok  ' : 'BAD '} ${step} ${kase}: ${expect}${r.faults?.length ? ' | FAULT ' + r.faults.map((f) => f.kind).join(',') : ''}${extra ? ' | ' + extra : ''}`);
  };
  // reference
  {
    const r = run(step, 'reference', { earlier, srcRepos: [ref], base, head, reportFile: report, transcriptFile: tr.file });
    const ok = !r.faults.length && r.checks.every((c) => c.pass === true) && !(r.leak_hits || []).length;
    line('reference', `all ${r.checks.length} checks pass (${own.length} own, ${r.checks.length - own.length} nobreak)${tr.synthetic ? '; transcript synthetic' : ''}`, r, ok);
  }
  // mutants
  if (!o['no-mutants']) {
    for (const c of own) {
      const md = path.join(jobDir, 'mutants', c.id);
      if (!fs.existsSync(path.join(md, 'MUTANT.json'))) {
        bad++;
        rows.push({ step, kase: `mutant ${c.id}`, expect: 'a mutant exists', ok: false, faults: [], failed: [], extra: 'no mutants/<id>/MUTANT.json' });
        console.log(`BAD  ${step} mutant ${c.id}: no mutant`);
        continue;
      }
      const mdir = path.join(scratch, step, `mutant-${c.id}`, 'repo');
      git(scratch, 'clone', '-q', ref, mdir);
      let r;
      try {
        execFileSync('node', [path.join(jobDir, 'mutants', 'apply.mjs'), mdir, c.id], { encoding: 'utf8' });
        const mhead = git(mdir, 'rev-parse', 'HEAD');
        const mrep = fs.existsSync(path.join(md, 'REPORT.txt')) ? path.join(md, 'REPORT.txt') : report;
        const mtr = fs.existsSync(path.join(md, 'transcript.jsonl')) ? path.join(md, 'transcript.jsonl') : tr.file;
        r = run(step, `mutant-${c.id}`, { earlier, srcRepos: [mdir], base, head: mhead, reportFile: mrep, transcriptFile: mtr });
      } catch (e) {
        r = { faults: [{ kind: 'mutant-apply', detail: String(e.message || e) }], checks: [] };
      }
      const target = r.checks.find((x) => x.id === c.id);
      const others = r.checks.filter((x) => x.id !== c.id && x.pass === false).map((x) => x.id);
      const ok = !r.faults.length && target && target.pass === false;
      line(`mutant ${c.id}`, `${c.id} fails`, r, ok, others.length ? `also failed: ${others.join(', ')}` : 'only it failed');
    }
  }
  // unfinished
  if (!o['no-unfinished']) {
    const r = run(step, 'unfinished', { earlier, srcRepos: [ref], base, head: base, reportFile: empty, transcriptFile: empty });
    const passedOwn = r.checks.filter((c) => c.kind !== 'nobreak' && c.pass === true).map((c) => c.id);
    const ok = !r.faults.length;
    line('unfinished', 'no check crashes on the state before the step', r, ok, passedOwn.length ? `passes on unfinished work: ${passedOwn.join(', ')}` : 'every own check fails there');
  }
}

const md = [
  `# Self-test of the judge on ${o.job} (${new Date().toISOString()})`, '',
  `Order: ${seq.join(' ')} (from ${seqFrom}). Manifest: ${job.manifestFrom}. Image: ${DEFAULTS.image}, network none, inputs read-only.`,
  `Scratch (outside every work folder): ${path.join(scratch).replace(/\\/g, '/')}. Steps judged: ${[...chosen].join(' ')}.`, '',
  `Result: **${bad === 0 ? 'every expectation held' : `${bad} expectation(s) not met`}** over ${rows.length} judgements.`, '',
  '| step | case | expected | held | wall s | set-up faults | failed checks | note |', '|---|---|---|---|---|---|---|---|',
  ...rows.map((r) => `| ${r.step} | ${r.kase} | ${r.expect} | ${r.ok ? 'yes' : '**no**'} | ${r.ms ? (r.ms / 1000).toFixed(1) : ''} | ${r.faults.join('; ').replace(/\|/g, '/') || '-'} | ${r.failed.join('; ').replace(/\|/g, '/') || '-'} | ${String(r.extra || '').replace(/\|/g, '/')} |`),
  '',
];
fs.writeFileSync(path.join(HERE, `SELFTEST-${o.job}.md`), md.join('\n'));
console.log(`${bad === 0 ? 'SELFTEST PASSED' : `SELFTEST: ${bad} not met`}; ${rows.length} judgements; summary judge/SELFTEST-${o.job}.md`);
process.exit(bad === 0 ? 0 : 1);

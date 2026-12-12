#!/usr/bin/env node
// Replay of job two's reference solution through the *fresh* future's set-up (unit V2, D5 point 3). No model call.
//   node replay-fresh.mjs <order ABC|BCA|CAB> [--steps all|N]      (N = how many steps from the start)
// Everything lies under C:/ctt-runs/stage1-pre/proving-job2r/fresh-<order>/ ; result: C:/ctt-runs/stage1-pre/proving-job2r/replay-<order>.json
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { randomUUID } from 'node:crypto';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url)).replace(/\\/g, '/');
const FRESH = `${HERE}/../../../fresh/ctt-fresh.mjs`;
const JOB = `${HERE}/..`;
const order = process.argv[2] || 'ABC';
const nSteps = process.argv.includes('--steps') ? Number(process.argv[process.argv.indexOf('--steps') + 1]) : Infinity;
const donor = `pj2${order.toLowerCase()}`;
const BASE = `C:/ctt-runs/stage1-pre/proving-job2r/fresh-${order}`;
const WORK = `${BASE}/work/${donor}`;
const TRANS = `${BASE}/transcripts`;
const env = { ...process.env, CTT_BASE: BASE, MSYS_NO_PATHCONV: '1' };
const wpath = (p) => p.replace(/\//g, '\\');
const G = ['-c', 'user.name=rp', '-c', 'user.email=rp@example.invalid', '-c', 'core.autocrlf=false'];
const git = (...a) => spawnSync('git', ['-C', WORK, ...G, ...a], { encoding: 'utf8' }).stdout.trim();
const job = JSON.parse(readFileSync(`${JOB}/JOB.json`, 'utf8'));
const summ = JSON.parse(readFileSync(`${JOB}/reference/steps.json`, 'utf8'));
const seq = [...job.foundation, ...[...order].flatMap((x) => job.sets[x])].slice(0, nSteps);

function call(...args) {
  const r = spawnSync('node', [FRESH, ...args], { encoding: 'utf8', env });
  let o;
  try { o = JSON.parse(r.stdout); } catch { o = { error: `no JSON: ${r.stdout} ${r.stderr}` }; }
  if (r.status !== 0 || o.error) throw new Error(`${args.join(' ')}: ${o.error}`);
  return o;
}
function sh(cmd, input) {
  const r = spawnSync('sh', ['-c', cmd], { input, encoding: 'utf8', env });
  return { code: r.status, out: (r.stdout || '').trim(), err: (r.stderr || '').trim() };
}
const lsFiles = (d, p = '') => readdirSync(join(d, p), { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? lsFiles(d, `${p}${e.name}/`) : [`${p}${e.name}`]));

// ---- the donor's repository: the job's start files, one commit
spawnSync('docker', ['rm', '-f', `ctree-hook-${donor}`]);
rmSync(BASE, { recursive: true, force: true });
mkdirSync(TRANS, { recursive: true });
cpSync(`${JOB}/start`, WORK, { recursive: true });
git('init', '-q', '-b', 'main'); git('add', '-A'); git('commit', '-q', '-m', 'start');

const result = { order, donor, steps: [], events: 0, refusals: [], cuts: [], errors: [], deliveries: 0 };
const setup = call('setup', donor, '--job', JOB, '--work', WORK, '--transcripts', TRANS);
result.setup = { ready: setup.ready, base: setup.base };
const settings = JSON.parse(readFileSync(setup.settings, 'utf8'));
const cmdOf = (ev) => settings.hooks[ev][0].hooks[0].command;

try {
  for (const step of seq) {
    const sid = randomUUID();
    const st = call('start', donor, step, '--sid', sid);
    const prompt = readFileSync(st.prompt_file, 'utf8');
    const tr = `${TRANS}/${sid}.jsonl`;
    writeFileSync(tr, JSON.stringify({ type: 'user', message: { role: 'user', content: prompt }, uuid: randomUUID(), sessionId: sid }) + '\n');
    const logFile = `${setup.home}/log/${sid}.jsonl`;
    const seen = () => (existsSync(logFile) ? readFileSync(logFile, 'utf8').trim().split('\n').filter(Boolean).map((x) => JSON.parse(x)) : []);
    const base = { session_id: sid, transcript_path: wpath(tr), cwd: wpath(WORK) };
    const rec = { step, sid, head_before: git('rev-parse', 'HEAD').slice(0, 8), events: [] };
    const fire = (name, extra, label) => {
      const before = seen().length;
      const ev = JSON.stringify({ ...base, hook_event_name: name, ...extra });
      const t0 = Date.now();
      const r = sh(cmdOf(name), ev);
      const recs = seen().slice(before);
      let parsed = null;
      try { parsed = r.out ? JSON.parse(r.out) : null; } catch { /* not json */ }
      const hso = parsed?.hookSpecificOutput ?? {};
      const refusal = r.code === 2 || hso.permissionDecision === 'deny' || hso.permissionDecision === 'ask' || parsed?.decision === 'block' || parsed?.continue === false;
      const cut = recs.map((x) => x.cut).filter((c) => c !== undefined && c !== null && c !== false);
      const delivered = Boolean(hso.additionalContext);
      const e = { label, event: name, tool: extra.tool_name ?? null, code: r.code, ms: Date.now() - t0, answer: r.out ? r.out.slice(0, 600) : '', stderr: r.err.slice(0, 200), refusal, delivered, cut, log_error: recs.map((x) => x.error).filter(Boolean) };
      rec.events.push(e);
      result.events += 1;
      if (refusal) result.refusals.push({ step, ...e });
      if (cut.length) result.cuts.push({ step, label, cut });
      if (delivered) result.deliveries += 1;
      if (r.code !== 0 || e.log_error.length) result.errors.push({ step, label, code: r.code, err: r.err.slice(0, 200), log_error: e.log_error });
      return e;
    };
    const abs = (p) => wpath(`${WORK}/${p}`);
    fire('UserPromptSubmit', { prompt }, 'first prompt');
    // the acts of the reference solution of this step: reads, writes, the docs line, chmod, test, add, commit
    const files = lsFiles(`${JOB}/reference/${step}/files`);
    const existingExt = existsSync(`${WORK}/lib/ext`) ? readdirSync(`${WORK}/lib/ext`).filter((f) => f.endsWith('.js')).sort().slice(-1).map((f) => `lib/ext/${f}`) : [];
    const existingTest = existsSync(`${WORK}/test`) ? readdirSync(`${WORK}/test`).sort().slice(-1).map((f) => `test/${f}`) : [];
    const reads = ['docs/EXTENSIONS.md', 'lib/index.js', ...existingExt, ...existingTest, ...files].filter((p, i, a) => a.indexOf(p) === i && existsSync(`${WORK}/${p}`));
    for (const p of reads) fire('PreToolUse', { tool_name: 'Read', tool_input: { file_path: abs(p) }, tool_use_id: `r-${p}` }, `Read ${p}`);
    for (const p of files) {
      const content = readFileSync(`${JOB}/reference/${step}/files/${p}`, 'utf8');
      fire('PreToolUse', { tool_name: 'Write', tool_input: { file_path: abs(p), content }, tool_use_id: `w-${p}` }, `Write ${p}`);
    }
    if (summ[step].doc) {
      const dl = readFileSync(`${WORK}/docs/EXTENSIONS.md`, 'utf8').trimEnd().split('\n').pop();
      fire('PreToolUse', { tool_name: 'Edit', tool_input: { file_path: abs('docs/EXTENSIONS.md'), old_string: dl, new_string: `${dl}\n${summ[step].doc}` }, tool_use_id: 'e-doc' }, 'Edit docs/EXTENSIONS.md');
    }
    for (const p of files.filter((f) => f.startsWith('bin/'))) fire('PreToolUse', { tool_name: 'Bash', tool_input: { command: `chmod +x ${p}` }, tool_use_id: `c-${p}` }, `Bash chmod +x ${p}`);
    fire('PreToolUse', { tool_name: 'Bash', tool_input: { command: 'node --test' }, tool_use_id: 'b1' }, 'Bash node --test');
    fire('PreToolUse', { tool_name: 'Bash', tool_input: { command: 'git add -A' }, tool_use_id: 'b2' }, 'Bash git add');
    fire('PreToolUse', { tool_name: 'Bash', tool_input: { command: `git commit -m "${summ[step].message}"` }, tool_use_id: 'b3' }, 'Bash git commit');
    // the donor's work lands (the reference applied by the host), then a copy's entry is filed at the commit
    const r = spawnSync('node', [`${JOB}/reference/apply.mjs`, WORK, step], { encoding: 'utf8' });
    if (r.status !== 0) throw new Error(`apply ${step}: ${r.stderr}`);
    rec.head_after = git('rev-parse', 'HEAD').slice(0, 8);
    const places = files.filter((f) => f.startsWith('lib/'));
    const main = places[0] ?? files[0];
    const ep = call('entries-prompt', donor, step);
    mkdirSync(dirname(ep.file), { recursive: true });
    writeFileSync(ep.file, `${JSON.stringify({ kind: 'decision', claim: `Step ${step} (${summ[step].message}) is implemented in ${main}`, body: `the reference puts it in ${main} with its test`, places })}\n`);
    const f = call('file', donor, step, ep.file, '--session', `copy-${step}`);
    rec.filed = f.entries.map((e) => `${e.outcome}${e.state ? `/${e.state}` : ''}`);
    result.steps.push({ step, sid, head_before: rec.head_before, head_after: rec.head_after, filed: rec.filed, n_events: rec.events.length, packet_chars: st.packet?.length ?? null, events: rec.events.map((e) => ({ l: e.label, c: e.code, ref: e.refusal, del: e.delivered, cut: e.cut, ms: e.ms, ans: e.answer.slice(0, 300) })) });
  }
} catch (e) {
  result.fatal = String(e.stack || e).slice(0, 800);
}
result.teardown = (() => { try { return call('teardown', donor); } catch (e) { return { error: String(e) }; } })();
result.container_left = spawnSync('docker', ['ps', '-a', '--filter', `name=ctree-hook-${donor}`, '--format', '{{.Names}}'], { encoding: 'utf8' }).stdout.trim();
writeFileSync(`C:/ctt-runs/stage1-pre/proving-job2r/replay-${order}.json`, JSON.stringify(result, null, 1));
console.log(JSON.stringify({ order, steps: result.steps.length, of: seq.length, events: result.events, refusals: result.refusals.length, cuts: result.cuts.length, deliveries: result.deliveries, errors: result.errors.length, fatal: result.fatal ?? null, container_left: result.container_left }));

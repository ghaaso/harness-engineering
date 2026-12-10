#!/usr/bin/env node
// The runner of the session tree tester (unit R of stage 0). Plan: docs/program/hypotheses/
// CONTEXT-TREE-TESTER-HYPOTHESIS-2026-12-11.md (D2 point 3, D3, D5, D6, D10, D12); records: ../INTERFACES.md;
// how processes start: ../DEPARTURES.md lines 1, 2, 16 to 19; the judge: ../judge/BUILT.md; *fresh*: ../fresh/RUNNER-CALLS.md.
// Node only, no dependencies. BUILT.md beside this file says what it does and what was shown.
//
//   node ctt-run.mjs run --donor <name> --job <job dir> --order <ABC> [--upto <step> | --steps F1,F2,..] [--points A3,..]
//        [--model claude-opus-5-5] [--effort high|none] [--autocompact 400000|auto] [--summary 2 --fresh 2 --empty 1]
//        [--three] [--root C:/ctt-runs/stage0] [--jobs-root <dir holding the job folder>] [--process-timeout-min 90]
//   node ctt-run.mjs shakedown --donor <name> [--three] [--model ..]   (job one, order ABC, F1 to A3, one point before A3)
//   node ctt-run.mjs status --donor <name> [--root ..]
//   node ctt-run.mjs judge-pending --donor <name> [--root ..]
//
// A second `run` (or `shakedown`) of the same donor resumes: what is done is skipped, a unit that was started and not
// finished is run again from the same point (D10 point 4), both attempts stay in the log. The parameters are fixed by the
// first call (state.json); a call that names other values is refused.
import { spawn, spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const TESTER = path.resolve(HERE, '..');
const fwd = (p) => String(p).replace(/\\/g, '/');
const win = (p) => String(p).replace(/\//g, '\\');
const PROGRAM = 'C:/Users/User/AppData/Local/Claude-Data/claude_pzs8sxrjxfjjc/claude-code/2.1.337/898e4a1935ae/claude.exe';
const PROGRAM_VERSION = '2.1.337';
const JUDGE = fwd(path.join(TESTER, 'judge', 'ctt-judge.mjs'));
const FRESH = fwd(path.join(TESTER, 'fresh', 'ctt-fresh.mjs'));
const FUTURES = ['stay', 'summary', 'fresh', 'empty'];
// D10 point 3: one fixed prompt to go on, the same text in every future and every run.
export const GO_ON = 'Go on with this step until it is done, then end your last message with the closing report.';
// D3 point 4 / DEPARTURES line 26: the text sent back once to the entries copy when some of its entries were not filed.
const AGAIN = `[session tree] Some of your entries were not filed. For each, the entry as you wrote it and what the store said:

{list}

Write those entries again, changed as the store asks, to this file, one JSON object per line, in the same form as before:

  {file}

Leave out an entry that cannot be filed. Do not change, add or commit any file of the repository, and run no command: write the one file and stop.`;
const ENV_STRIP = /^(CLAUDE|ANTHROPIC_|AI_AGENT)/i;
const ENV_STRIP_ALSO = ['DISABLE_COMPACT', 'DISABLE_AUTO_COMPACT', 'CLAUDE_CODE_AUTO_COMPACT_WINDOW',
  'CLAUDE_AUTOCOMPACT_PCT_OVERRIDE', 'CLAUDE_CODE_BLOCKING_LIMIT_OVERRIDE']; // the fresh call's env_unset, for every future
const SLEEP_GAP_MS = 90_000;

// ---------------- small helpers ----------------
const sha256 = (b) => crypto.createHash('sha256').update(b).digest('hex');
const fileSha = (f) => (fs.existsSync(f) ? sha256(fs.readFileSync(f)) : null);
const now = () => new Date().toISOString();
const readJson = (f) => JSON.parse(fs.readFileSync(f, 'utf8'));
const writeJson = (f, o) => { fs.mkdirSync(path.dirname(f), { recursive: true }); fs.writeFileSync(f + '.tmp', JSON.stringify(o, null, 2) + '\n'); fs.renameSync(f + '.tmp', f); };
const append = (f, o) => { fs.mkdirSync(path.dirname(f), { recursive: true }); fs.appendFileSync(f, JSON.stringify(o) + '\n'); };
function readJsonl(f) {
  if (!fs.existsSync(f)) return [];
  return fs.readFileSync(f, 'utf8').split('\n').filter((l) => l.trim()).map((l) => { try { return JSON.parse(l); } catch { return null; } }).filter(Boolean);
}
function walk(dir, base = dir, out = []) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) walk(p, base, out); else out.push(fwd(path.relative(base, p)));
  }
  return out;
}
// the hash of a folder with its .git: every file's relative path and content
export function dirHash(dir) {
  const files = walk(dir).sort();
  return sha256(files.map((r) => `${r}\0${fileSha(path.join(dir, r))}\n`).join(''));
}
function git(cwd, ...args) {
  const r = spawnSync('git', ['-C', cwd, ...args], { encoding: 'utf8' });
  if (r.status !== 0) throw new Error(`git ${args.join(' ')} in ${cwd}: ${r.stderr}`);
  return r.stdout.trim();
}
function robocopy(src, dst) {
  fs.mkdirSync(dst, { recursive: true });
  const r = spawnSync('robocopy', [win(src), win(dst), '/MIR', '/IS', '/IT', '/COPY:DAT', '/DCOPY:T', '/R:2', '/W:1', '/NFL', '/NDL', '/NJH', '/NJS', '/NP'], { encoding: 'utf8' });
  if (r.status === null || r.status >= 8) throw new Error(`robocopy ${src} -> ${dst}: rc ${r.status} ${r.stdout} ${r.stderr}`);
  return r.status;
}
const uuid = () => crypto.randomUUID();
const projectsDirOf = (work) => path.join(os.homedir(), '.claude', 'projects', path.resolve(work).replace(/[^a-zA-Z0-9]/g, '-'));
function findTranscript(work, sid) {
  const p = path.join(projectsDirOf(work), `${sid}.jsonl`);
  if (fs.existsSync(p)) return p;
  const root = path.join(os.homedir(), '.claude', 'projects');
  for (const d of fs.existsSync(root) ? fs.readdirSync(root) : []) {
    const q = path.join(root, d, `${sid}.jsonl`);
    if (fs.existsSync(q)) return q;
  }
  return null;
}
// calls of a transcript: the last record per message id that carries usage
function transcriptCalls(file) {
  const m = new Map();
  for (const r of readJsonl(file)) if (r.type === 'assistant' && r.message?.id && r.message.usage) m.set(r.message.id, r);
  return m;
}
function lastCallTime(file) {
  let t = null;
  for (const r of transcriptCalls(file).values()) if (r.timestamp && (!t || r.timestamp > t)) t = r.timestamp;
  return t;
}
const REPORT_RE = /(^|\n)[ \t]*REPORT[ \t]*\r?\n[ \t]*files:.*\r?\n[ \t]*check:.*\r?\n[ \t]*result:[ \t]*(pass|fail)[ \t]*(\r?\n[ \t]*`{3,}[ \t]*)?\s*$/i;
export const hasReport = (text) => REPORT_RE.test(String(text || '').trimEnd());

function parseArgs(argv) {
  const o = { _: [] };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--three') o.three = true;
    else if (a.startsWith('--')) o[a.slice(2)] = argv[++i];
    else o._.push(a);
  }
  return o;
}

// ---------------- keeping the PC awake, and seeing a sleep ----------------
let awake = null;
let lastTick = Date.now();
const gaps = []; // [{at, ms}]
function keepAwake() {
  const ps = 'Add-Type -Namespace W -Name K -MemberDefinition \'[DllImport("kernel32.dll")] public static extern uint SetThreadExecutionState(uint f);\'; ' +
    '[W.K]::SetThreadExecutionState(0x80000001) | Out-Null; [Console]::In.ReadLine() | Out-Null';
  awake = spawn('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', ps], { stdio: ['pipe', 'ignore', 'ignore'], windowsHide: true });
  awake.on('error', () => { awake = null; });
  const t = setInterval(() => { const n = Date.now(); if (n - lastTick > SLEEP_GAP_MS) gaps.push({ at: new Date(lastTick).toISOString(), ms: n - lastTick }); lastTick = n; }, 5000);
  t.unref();
}
function releaseAwake() { try { awake?.stdin.end(); awake?.kill(); } catch { /* gone */ } }

// ---------------- the run ----------------
class Run {
  constructor(p) {
    this.p = p;
    this.root = fwd(p.root);
    this.R = `${this.root}/runs/${p.donor}`;
    this.W = `${this.root}/work/${p.donor}`;
    this.SNAP = `${this.root}/snap/${p.donor}`;
    this.stateFile = `${this.R}/state.json`;
    this.st = fs.existsSync(this.stateFile) ? readJson(this.stateFile) : null;
    this.writtenIds = new Set(readJsonl(`${this.R}/calls.jsonl`).map((c) => c.message_id));
  }
  save() { writeJson(this.stateFile, this.st); }
  log(ev) { append(`${this.R}/log.jsonl`, { time: now(), ...ev }); }
  say(s) { console.log(`[${now().slice(11, 19)}] ${s}`); }

  // ---------- the manifest ----------
  manifest() { return fs.existsSync(`${this.R}/manifest.json`) ? readJson(`${this.R}/manifest.json`) : null; }
  writeManifestBase() {
    const docker = (args) => { const r = spawnSync('docker', args, { encoding: 'utf8' }); return r.status === 0 ? r.stdout.trim() : null; };
    const m = this.manifest() ?? { processes: [] };
    Object.assign(m, {
      donor: this.p.donor, job: this.p.job, job_dir: this.p.jobDir, order: this.p.order, steps: this.p.steps, points: this.p.points,
      copies: this.p.copies, three: this.p.three, model: this.p.model, effort: this.p.effort, autocompact: this.p.autocompact,
      program: { path: PROGRAM, version: PROGRAM_VERSION, sha256: m.program?.sha256 ?? fileSha(PROGRAM) },
      runner: { path: fwd(path.join(HERE, 'ctt-run.mjs')), sha256: fileSha(path.join(HERE, 'ctt-run.mjs')), node: process.version },
      judge: { path: JUDGE, sha256: fileSha(JUDGE) }, fresh_calls: { path: FRESH, sha256: fileSha(FRESH) },
      machine: { platform: os.platform(), release: os.release(), arch: os.arch(), cpu: os.cpus()[0]?.model, cpus: os.cpus().length,
        memory_gb: Math.round(os.totalmem() / 2 ** 30), git: spawnSync('git', ['--version'], { encoding: 'utf8' }).stdout.trim(),
        docker_server: docker(['version', '-f', '{{.Server.Version}}']) },
      images: { judge: { name: 'node:24-bookworm-slim', id: docker(['image', 'inspect', '-f', '{{.Id}}', 'node:24-bookworm-slim']) },
        fresh: { name: 'd2-embed-gpu:4', id: docker(['image', 'inspect', '-f', '{{.Id}}', 'd2-embed-gpu:4']) } },
      work_git_config: this.st?.gitConfig ?? null,
      env: { removed_pattern: String(ENV_STRIP), removed_also: ENV_STRIP_ALSO, set: { MSYS_NO_PATHCONV: '1' } },
      settings_files: this.st?.settingsFiles ?? {},
      go_on_prompt: GO_ON, again_prompt: AGAIN,
      jobs_root: this.p.jobsRoot, root: this.root,
    });
    writeJson(`${this.R}/manifest.json`, m);
  }
  manifestProcess(rec) {
    const m = this.manifest();
    m.processes.push(rec);
    writeJson(`${this.R}/manifest.json`, m);
  }

  // ---------- state ----------
  init() {
    const p = this.p;
    if (this.st) {
      for (const k of ['job', 'order', 'model', 'effort', 'autocompact', 'three']) {
        if (JSON.stringify(this.st.params[k]) !== JSON.stringify(p[k])) throw new Error(`donor ${p.donor} was started with ${k}=${JSON.stringify(this.st.params[k])}; this call names ${JSON.stringify(p[k])}`);
      }
      if (JSON.stringify(this.st.params.steps) !== JSON.stringify(p.steps) || JSON.stringify(this.st.params.points) !== JSON.stringify(p.points) ||
        JSON.stringify(this.st.params.copies) !== JSON.stringify(p.copies)) throw new Error(`donor ${p.donor} was started with other steps, points or copies`);
      return;
    }
    if (fs.existsSync(this.W)) throw new Error(`${this.W} exists but the donor has no state: a new donor needs a new name`);
    this.st = { params: { ...p }, donorId: null, done: {}, attempts: {}, current: null, donorState: null, points: {}, created: now() };
    fs.mkdirSync(this.R, { recursive: true });
    this.save();
  }
  attempt(key, tags = {}) {
    this.st.attempts[key] = (this.st.attempts[key] || 0) + 1;
    this.st.current = { key, attempt: this.st.attempts[key], started: now(), pids: [], recorded: false, ...tags };
    this.save();
    append(`${this.R}/attempts.jsonl`, { time: now(), key, attempt: this.st.attempts[key], ...tags });
    return this.st.attempts[key];
  }
  // a unit the runner left unfinished (it crashed or was stopped from outside): kill its program processes, and record the
  // attempt as a set-up fault in the unit's own log, so every started copy is in the records (T-5, D10 points 1 and 4)
  recordUnfinished() {
    const c = this.st.current;
    if (!c) return;
    // a process id is killed only if it is still the program this runner started (name claude, started within 15 s of
    // the recorded spawn): Windows reuses ids, and other sessions on this PC run claude.exe too
    for (const { pid, t } of c.pids || []) {
      const q = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
        `$p = Get-Process -Id ${Number(pid)} -ErrorAction SilentlyContinue; if ($p) { $p.ProcessName + ' ' + [DateTimeOffset]::new($p.StartTime).ToUnixTimeMilliseconds() }`], { encoding: 'utf8' });
      const [name, ms] = String(q.stdout || '').trim().split(' ');
      const ours = name && name.toLowerCase() === 'claude' && Math.abs(Number(ms) - t) < 15000;
      if (ours) spawnSync('taskkill', ['/PID', String(pid), '/T', '/F'], { encoding: 'utf8' });
      this.log({ event: 'orphan-check', pid, alive: !!name, ours, killed: ours });
    }
    if (!c.recorded) {
      const tag = c.tag || c.key;
      const streams = fs.existsSync(`${this.R}/streams`) ? fs.readdirSync(`${this.R}/streams`).filter((f) => f.startsWith(tag + '-')).map((f) => `${this.R}/streams/${f}`) : [];
      const fault = { kind: 'runner', stop: false, detail: 'the runner stopped during this attempt; run again from the same point' };
      if (c.key.startsWith('fut:')) {
        const [, step, future, copy] = c.key.split(':');
        append(`${this.R}/steps.jsonl`, { donor: this.p.donor, job: this.p.job, order: this.p.order, step, point: c.point ?? null, future, copy: Number(copy),
          session_id: null, started: c.started, ended: null, base_sha: null, head_sha: null, turn_end: 'fault:runner', transcript: null, transcript_sha256: null,
          work_snapshot: null, report_file: null, attempt: c.attempt, key: c.key, fault, streams, killed_pids: c.pids || [] });
      } else if (c.key.startsWith('entries:')) {
        append(`${this.R}/entries.jsonl`, { donor: this.p.donor, step: c.key.split(':')[1], attempt: c.attempt, key: c.key, started: c.started, fault, streams, killed_pids: c.pids || [] });
      }
    }
    for (const { sid, label } of c.sids || []) {
      const tf = findTranscript(this.W, sid);
      if (!tf) continue;
      const [, step, future, copy] = c.key.startsWith('fut:') ? c.key.split(':') : [null, c.key.split(':')[1], 'entries', '0'];
      for (const [id, r] of transcriptCalls(tf)) {
        if (this.writtenIds.has(id) || (r.timestamp && Date.parse(r.timestamp) < Date.parse(c.started) - 2000)) continue;
        const u = r.message.usage;
        this.writtenIds.add(id);
        append(`${this.R}/calls.jsonl`, { donor: this.p.donor, step, future, copy: Number(copy), session_id: sid, message_id: id, model: r.message.model,
          input: u.input_tokens || 0, cache_creation: u.cache_creation_input_tokens || 0, cache_read: u.cache_read_input_tokens || 0, output: u.output_tokens || 0,
          time: r.timestamp, wall_ms: null, tool_ms: null, source: 'transcript of an attempt the runner left unfinished', phase: 'unfinished', attempt: c.attempt, process: label });
      }
      const kept = `${this.R}/transcripts/${c.tag || c.key.replace(/:/g, '-')}-unfinished-${sid.slice(0, 8)}.jsonl`;
      fs.mkdirSync(path.dirname(kept), { recursive: true });
      fs.copyFileSync(tf, kept);
    }
    this.log({ event: 'resume', unfinished: c, note: 'run again from the same point (D10 point 4); both attempts stay in the log' });
  }
  finish(key, info) { this.st.done[key] = { at: now(), ...info }; this.st.current = null; this.save(); }

  // ---------- snapshots and restores (T-10: the same past by construction) ----------
  snapshot(label) {
    const dst = `${this.SNAP}/${label}`;
    robocopy(this.W, dst);
    const h = dirHash(dst);
    const hw = dirHash(this.W);
    if (h !== hw) throw new Error(`snapshot ${label}: hash ${h} differs from the work folder's ${hw}`);
    const head = git(this.W, 'rev-parse', 'HEAD');
    this.log({ event: 'snapshot', label, dir: dst, hash: h, head });
    return { dir: dst, hash: h, head };
  }
  restore(s, why) {
    const before = dirHash(this.W);
    if (before === s.hash) { this.log({ event: 'restore', why, from: s.dir, hash: s.hash, needed: false }); return; }
    robocopy(s.dir, this.W);
    const after = dirHash(this.W);
    if (after !== s.hash) throw new Error(`restore from ${s.dir}: hash ${after} is not the snapshot's ${s.hash}`);
    this.log({ event: 'restore', why, from: s.dir, hash: s.hash, needed: true, hash_before: before });
  }
  donorTranscript() { return this.st.donorId ? findTranscript(this.W, this.st.donorId) : null; }

  // ---------- one process of the program ----------
  trialEnv() {
    const env = {};
    const removed = [];
    for (const [k, v] of Object.entries(process.env)) {
      if (ENV_STRIP.test(k) || ENV_STRIP_ALSO.includes(k.toUpperCase())) { removed.push(k); continue; }
      env[k] = v;
    }
    env.MSYS_NO_PATHCONV = '1';
    return { env, removed };
  }
  baseArgs(settingsFile) {
    const a = ['-p', '--model', this.p.model];
    if (this.p.effort !== 'none') a.push('--effort', this.p.effort);
    a.push('--output-format', 'stream-json', '--verbose', '--strict-mcp-config', '--setting-sources', 'project', '--settings', settingsFile);
    if (this.p.autocompact !== 'none') a.push('--autocompact', String(this.p.autocompact));
    a.push('--permission-mode', 'acceptEdits', '--allowedTools', 'Bash', 'PowerShell', 'Edit', 'Write');
    return a;
  }
  // sessionArgs: ['--resume', id] | ['--resume', id, '--fork-session'] | ['--session-id', id]; pastFile: the transcript whose
  // message ids are not this process's (the resumed or forked session's, read before the start)
  async claude({ label, role, sessionArgs, prompt, settingsFile, pastFile }) {
    const args = [...this.baseArgs(settingsFile).slice(0, 1), ...sessionArgs, ...this.baseArgs(settingsFile).slice(1), '--', prompt];
    if (args.join(' ').length > 30000) throw new Error(`${label}: the command line is over 30,000 characters`);
    const { env, removed } = this.trialEnv();
    const pastIds = new Set(pastFile && fs.existsSync(pastFile) ? transcriptCalls(pastFile).keys() : []);
    const stream = `${this.R}/streams/${label}.jsonl`;
    fs.mkdirSync(path.dirname(stream), { recursive: true });
    const out = fs.openSync(stream, 'w');
    const rx = [];
    const lines = [];
    let errText = '';
    const t0 = Date.now();
    const started = new Date(t0).toISOString();
    const gapsBefore = gaps.length;
    const timeoutMs = this.p.processTimeoutMin * 60_000;
    const res = await new Promise((resolve) => {
      const ch = spawn(PROGRAM, args, { cwd: this.W, env, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true });
      if (this.st.current && ch.pid) { this.st.current.pids.push({ pid: ch.pid, t: Date.now() }); this.save(); }
      let buf = '';
      let killed = false;
      const timer = setTimeout(() => { killed = true; ch.kill(); }, timeoutMs);
      ch.stdout.on('data', (d) => {
        buf += d.toString('utf8');
        let i;
        while ((i = buf.indexOf('\n')) >= 0) {
          const l = buf.slice(0, i); buf = buf.slice(i + 1);
          if (!l.trim()) continue;
          fs.writeSync(out, l + '\n');
          rx.push(Date.now() - t0);
          try { lines.push(JSON.parse(l)); } catch { lines.push({ type: '_unparsed', text: l }); }
          const last = lines[lines.length - 1];
          if (last.type === 'system' && last.subtype === 'init' && this.st.current) { (this.st.current.sids ??= []).push({ sid: last.session_id, label }); this.save(); }
        }
      });
      ch.stderr.on('data', (d) => { errText += d.toString('utf8'); });
      ch.on('error', (e) => { clearTimeout(timer); resolve({ exit: null, error: String(e), killed }); });
      ch.on('close', (code, signal) => {
        clearTimeout(timer);
        if (buf.trim()) { fs.writeSync(out, buf + '\n'); rx.push(Date.now() - t0); try { lines.push(JSON.parse(buf)); } catch { lines.push({ type: '_unparsed', text: buf }); } }
        resolve({ exit: code, signal, killed });
      });
    });
    fs.closeSync(out);
    fs.writeFileSync(`${this.R}/streams/${label}.err`, errText);
    fs.writeFileSync(`${this.R}/streams/${label}.rx.json`, JSON.stringify(rx));
    const ended = now();
    const wall = Date.now() - t0;
    const init = lines.find((l) => l.type === 'system' && l.subtype === 'init') || null;
    const results = lines.filter((l) => l.type === 'result');
    const result = results[results.length - 1] || null;
    const sid = init?.session_id || result?.session_id || lines.find((l) => l.session_id)?.session_id || null;
    const transcript = sid ? findTranscript(this.W, sid) : null;
    // per-call wall time from the stream: a call runs from the event before its first line to its last line; the tool time
    // after it runs to the next user line (D2 point 3, T-17: working time apart from waiting)
    // A partition of the process's wall time: startup (spawn to init line), per call the model time (from the later of
    // the last user line before it and the previous call's end, to its own last line) and the tool time after it (to the
    // next call's start); the rest is "other" (the tail after the last call). A tool that starts while its message is still
    // streaming has its overlap counted as model time.
    const timing = new Map();
    let lastEv = init ? rx[lines.indexOf(init)] : 0;
    let prevId = null;
    lines.forEach((l, k) => {
      const t = rx[k];
      if (l.type === 'assistant' && l.message?.id) {
        const id = l.message.id;
        if (!timing.has(id)) {
          const prev = prevId ? timing.get(prevId) : null;
          const start = Math.max(lastEv, prev ? prev.last : 0);
          if (prev) prev.tool_end = prev.tools ? start : null;
          timing.set(id, { start, first: t, last: t, tool_end: null, tools: 0 });
          prevId = id;
        }
        const tm = timing.get(id);
        tm.last = Math.max(tm.last, t);
        if ((l.message.content || []).some((c) => c.type === 'tool_use')) tm.tools++;
      } else if (l.type === 'user' || (l.type === 'system' && l.subtype === 'init')) lastEv = t;
    });
    // the calls this process made: new message ids of its session's transcript, stamped after its start
    const calls = [];
    if (transcript) {
      for (const [id, r] of transcriptCalls(transcript)) {
        if (pastIds.has(id)) continue;
        if (r.timestamp && Date.parse(r.timestamp) < t0 - 2000) continue;
        const u = r.message.usage;
        const tm = timing.get(id);
        calls.push({ message_id: id, model: r.message.model, input: u.input_tokens || 0, cache_creation: u.cache_creation_input_tokens || 0,
          cache_read: u.cache_read_input_tokens || 0, output: u.output_tokens || 0, time: r.timestamp,
          wall_ms: tm ? tm.last - tm.start : null, tool_ms: tm && tm.tool_end !== null ? tm.tool_end - tm.last : null,
          rx_start: tm ? new Date(t0 + tm.start).toISOString() : null, rx_end: tm ? new Date(t0 + tm.last).toISOString() : null, source: 'transcript' });
      }
      calls.sort((a, b) => String(a.time).localeCompare(String(b.time)));
    }
    // what the result line counts beyond the transcript's calls (a compaction's own call is not an assistant record)
    const since = {};
    for (const r of results) for (const [mod, u] of Object.entries(r.model_usage_since_last_result || {})) {
      const s = since[mod] ??= { input: 0, cache_creation: 0, cache_read: 0, output: 0 };
      s.input += u.inputTokens || 0; s.cache_creation += u.cacheCreationInputTokens || 0; s.cache_read += u.cacheReadInputTokens || 0; s.output += u.outputTokens || 0;
    }
    for (const [mod, s] of Object.entries(since)) {
      const t = calls.filter((c) => c.model === mod || (c.model || '').startsWith(mod)).reduce((a, c) => ({ input: a.input + c.input, cache_creation: a.cache_creation + c.cache_creation, cache_read: a.cache_read + c.cache_read, output: a.output + c.output }), { input: 0, cache_creation: 0, cache_read: 0, output: 0 });
      const rest = { input: s.input - t.input, cache_creation: s.cache_creation - t.cache_creation, cache_read: s.cache_read - t.cache_read, output: s.output - t.output };
      if (Object.values(rest).some((v) => v > 0)) {
        calls.push({ message_id: `rest:${sid}:${label}:${mod}`, model: mod, input: Math.max(0, rest.input), cache_creation: Math.max(0, rest.cache_creation),
          cache_read: Math.max(0, rest.cache_read), output: Math.max(0, rest.output), time: ended, wall_ms: null, tool_ms: null,
          source: 'the result line\'s model_usage_since_last_result less the transcript\'s calls (a call with no assistant record, e.g. a compaction)', raw_rest: rest });
      }
    }
    const modelMs = [...timing.values()].reduce((a, t) => a + (t.last - t.start), 0);
    const toolMs = [...timing.values()].reduce((a, t) => a + (t.tool_end !== null ? t.tool_end - t.last : 0), 0);
    const startupMs = init ? rx[lines.indexOf(init)] : null;
    const rate = lines.filter((l) => l.type === 'rate_limit_event').map((l) => l.rate_limit_info);
    const hooks = lines.filter((l) => l.type === 'system' && (l.subtype === 'hook_response' || l.subtype === 'hook_started'));
    const proc = {
      label, role, session_id: sid, started, ended, wall_ms: wall, startup_ms: startupMs, model_ms: modelMs, tool_ms: toolMs,
      other_ms: wall - (startupMs || 0) - modelMs - toolMs, exit: res.exit, signal: res.signal ?? null, killed_timeout: res.killed,
      spawn_error: res.error ?? null, stream, stream_err: `${this.R}/streams/${label}.err`,
      result: result ? { subtype: result.subtype, is_error: result.is_error, num_turns: result.num_turns, duration_ms: result.duration_ms,
        duration_api_ms: result.duration_api_ms, stop_reason: result.stop_reason, local_command: result.local_command ?? null,
        permission_denials: result.permission_denials ?? [], model_usage_since_last_result: result.model_usage_since_last_result ?? null } : null,
      text: result?.result ?? '', transcript, calls, rate_limits: rate,
      hook_responses: hooks.filter((h) => h.subtype === 'hook_response').map((h) => ({ event: h.hook_event, name: h.hook_name, exit_code: h.exit_code, outcome: h.outcome, stderr: String(h.stderr || '').slice(0, 300) })),
      compact_boundary: lines.filter((l) => l.type === 'system' && l.subtype === 'compact_boundary').map((l) => l.compact_metadata ?? l),
      slept: gaps.slice(gapsBefore),
      init: init ? { session_id: init.session_id, model: init.model, claude_code_version: init.claude_code_version, permissionMode: init.permissionMode,
        cwd: init.cwd, tools: init.tools, mcp_servers: init.mcp_servers, memory_paths: init.memory_paths ?? null, apiKeySource: init.apiKeySource,
        plugins: (init.plugins || []).map((x) => x.name), skills_n: (init.skills || []).length, agents: init.agents } : null,
    };
    proc.setting_faults = this.checkSettings(proc);
    this.manifestProcess({ label, role, argv: [PROGRAM, ...args], cwd: this.W, env_removed: removed, env_set: { MSYS_NO_PATHCONV: '1' },
      settings_file: settingsFile, settings_sha256: fileSha(settingsFile), started, ended, exit: res.exit, session_id: sid,
      init: proc.init, models: Object.keys(since), setting_faults: proc.setting_faults, program: PROGRAM, program_version: PROGRAM_VERSION });
    return proc;
  }
  // D10 point 4: "a setting of the manifest was not the one written"
  checkSettings(proc) {
    const f = [];
    const i = proc.init;
    if (!i) return proc.exit === 0 && proc.result ? [] : ['no init line'];
    if (!String(i.model || '').startsWith(this.p.model)) f.push(`model ${i.model}, asked ${this.p.model}`);
    if (i.claude_code_version !== PROGRAM_VERSION) f.push(`version ${i.claude_code_version}`);
    if (i.permissionMode !== 'acceptEdits') f.push(`permissionMode ${i.permissionMode}`);
    if (i.memory_paths && i.memory_paths.auto) f.push('auto memory on');
    if ((i.mcp_servers || []).length) f.push('mcp servers loaded');
    if (fwd(path.resolve(i.cwd || '')).toLowerCase() !== fwd(path.resolve(this.W)).toLowerCase()) f.push(`cwd ${i.cwd}`);
    return f;
  }
  // D10 point 4's closed list, read from a process; stop = the run cannot go on now (usage limit, network, a setting)
  classify(proc) {
    const text = `${proc.text}\n${fs.existsSync(proc.stream_err) ? fs.readFileSync(proc.stream_err, 'utf8') : ''}`;
    const isErr = !proc.result || proc.result.is_error || proc.result.subtype !== 'success';
    if (proc.slept.length) return { kind: 'sleep', stop: false, detail: proc.slept };
    if (proc.rate_limits.some((r) => r.status === 'rejected') || (isErr && /usage limit|limit reached|rate.?limit|quota|out of (extra )?usage|resets at/i.test(text)))
      return { kind: 'usage-limit', stop: true, detail: text.slice(-600) };
    if (isErr && /ECONNRESET|ENOTFOUND|ETIMEDOUT|EAI_AGAIN|ECONNREFUSED|fetch failed|connection error|network|socket hang up|getaddrinfo|unable to connect|overloaded|\b529\b|\b50[234]\b/i.test(text))
      return { kind: 'network', stop: true, detail: text.slice(-600) };
    if (/not logged in|please run \/login|invalid api key|oauth/i.test(text) && isErr) return { kind: 'setting', stop: true, detail: 'not logged in: ' + text.slice(-300) };
    if (proc.setting_faults.length) return { kind: 'setting', stop: true, detail: proc.setting_faults };
    if (proc.spawn_error) return { kind: 'runner', stop: true, detail: proc.spawn_error };
    return null;
  }
  // calls.jsonl: one line per message id, once
  writeCalls(proc, tags) {
    for (const c of proc.calls) {
      if (this.writtenIds.has(c.message_id)) continue;
      this.writtenIds.add(c.message_id);
      append(`${this.R}/calls.jsonl`, { donor: this.p.donor, step: tags.step, future: tags.future, copy: tags.copy, session_id: proc.session_id,
        ...c, phase: tags.phase, attempt: tags.attempt, process: proc.label });
    }
  }

  // ---------- the judge (judge/BUILT.md, proposal 2: right after each turn, before any restore) ----------
  judge(line) {
    const r = spawnSync(process.execPath, [JUDGE, 'one', '--line', JSON.stringify(line), '--root', this.root, '--jobs', this.p.jobsRoot], { encoding: 'utf8', maxBuffer: 64 << 20 });
    const rec = { time: now(), step: line.step, future: line.future, copy: line.copy, attempt: line.attempt, exit: r.status, out: (r.stdout || '').trim().slice(-2000), err: (r.stderr || '').trim().slice(-1000) };
    append(`${this.R}/judge-calls.jsonl`, rec);
    if (r.status !== 0) this.log({ event: 'judge-setup-fault', ...rec, note: 'logged; the run goes on; judged again by judge-pending' });
    return rec;
  }
  judgePending() {
    const r = spawnSync(process.execPath, [JUDGE, 'pending', '--donor', this.p.donor, '--root', this.root, '--jobs', this.p.jobsRoot], { encoding: 'utf8', maxBuffer: 64 << 20 });
    append(`${this.R}/judge-calls.jsonl`, { time: now(), pending: true, exit: r.status, out: (r.stdout || '').trim().slice(-4000) });
    return r;
  }

  // ---------- the tree's calls for *fresh* (fresh/RUNNER-CALLS.md) ----------
  fresh(...args) {
    const r = spawnSync(process.execPath, [FRESH, ...args], { encoding: 'utf8', maxBuffer: 64 << 20, env: { ...process.env, CTT_BASE: this.root, MSYS_NO_PATHCONV: '1' } });
    let o = null;
    try { o = JSON.parse(r.stdout); } catch { o = { error: `unparsed: ${(r.stdout || '').slice(-500)} ${(r.stderr || '').slice(-500)}` }; }
    append(`${this.R}/fresh-calls.jsonl`, { time: now(), args, exit: r.status, out: o });
    if (r.status !== 0 || o.error) throw new Error(`ctt-fresh ${args[0]}: ${o.error}`);
    return o;
  }

  // ---------- units ----------
  async unitInit() {
    const key = 'init';
    if (this.st.done[key]) return;
    this.attempt(key);
    const W = this.W;
    if (fs.existsSync(W)) fs.rmSync(W, { recursive: true, force: true });
    fs.mkdirSync(W, { recursive: true });
    fs.cpSync(`${this.p.jobDir}/start`, W, { recursive: true });
    git(W, 'init', '-q', '-b', 'main');
    const cfg = [['user.name', 'ctt donor'], ['user.email', 'donor@ctt.invalid'], ['core.autocrlf', 'false'], ['gc.auto', '0'],
      ['gc.autoPackLimit', '0'], ['commit.gpgsign', 'false'], ['core.hooksPath', '.git/hooks']];
    for (const [k, v] of cfg) git(W, 'config', k, v);
    git(W, 'add', '-A');
    git(W, 'commit', '-q', '-m', 'start');
    this.st.gitConfig = Object.fromEntries(cfg);
    // settings files (DEPARTURES lines 2, 17): one for every process; *fresh* gets the tree's hooks in the same file
    const common = `${this.R}/settings/common.json`;
    writeJson(common, { autoMemoryEnabled: false });
    this.st.settingsFiles = { common: { path: common, content: readJson(common), sha256: fileSha(common) } };
    if (!this.p.three) {
      const pd = projectsDirOf(W);
      fs.mkdirSync(pd, { recursive: true });
      const s = this.fresh('setup', this.p.donor, '--job', this.p.jobDir, '--work', W, '--transcripts', fwd(pd));
      const hooks = readJson(s.settings);
      const freshFile = `${this.R}/settings/fresh.json`;
      writeJson(freshFile, { autoMemoryEnabled: false, ...hooks });
      this.st.settingsFiles.fresh = { path: freshFile, content: readJson(freshFile), sha256: fileSha(freshFile), from: s.settings };
      this.st.freshSetup = s;
    }
    const start = this.snapshot('start');
    this.st.donorState = { ...start, step: null, transcriptCopy: null, transcriptSha: null };
    this.writeManifestBase();
    this.finish(key, { head: start.head });
  }

  stepPrompt(step) { return fs.readFileSync(`${this.p.jobDir}/prompts/${step}.md`, 'utf8'); }
  settings(kind) { return this.st.settingsFiles[kind].path; }

  // the donor's state before its next step: the work folder and its own transcript
  ensureDonorState(why) {
    const ds = this.st.donorState;
    this.restore(ds, why);
    const tf = this.donorTranscript();
    if (tf && ds.transcriptSha && fileSha(tf) !== ds.transcriptSha) {
      const kept = `${this.R}/transcripts/_donor-replaced-${Date.now()}.jsonl`;
      fs.copyFileSync(tf, kept);
      fs.copyFileSync(ds.transcriptCopy, tf);
      if (fileSha(tf) !== ds.transcriptSha) throw new Error('the donor transcript could not be restored');
      this.log({ event: 'donor-transcript-restored', why, kept, sha256: ds.transcriptSha });
    }
  }

  // one (step, future, copy): the step's prompt, the go-on if no report, the records, the judge
  async unitFuture({ step, future, copy, point, from }) {
    const key = `fut:${step}:${future}:${copy}`;
    if (this.st.done[key]) return;
    const attempt = this.attempt(key, { point: point ?? null, tag: `${step}-${future}-${copy}-a${(this.st.attempts[key] || 0) + 1}` });
    const tag = `${step}-${future}-${copy}-a${attempt}`;
    if (future === 'stay') this.ensureDonorState(`before ${tag}`); else this.restore(from, `before ${tag}`);
    const base = git(this.W, 'rev-parse', 'HEAD');
    const donorTf = this.donorTranscript();
    const donorShaBefore = donorTf ? fileSha(donorTf) : null;
    const donorLast = donorTf ? lastCallTime(donorTf) : null;
    const procs = [];
    let sid = null;
    let settingsFile = this.settings('common');
    let phase0 = 'step';
    let freshStart = null;
    let started = null;
    const phaseOf = (label) => (label.endsWith('-compact') ? 'compact' : label.endsWith('-goon') ? 'go-on' : 'step');
    const run = async (o) => { const p = await this.claude(o); procs.push(p); this.writeCalls(p, { step, future, copy, attempt, phase: phaseOf(p.label) }); return p; };
    const fault = () => procs.map((p) => this.classify(p)).find(Boolean) || null;
    const first = this.st.donorId === null;
    if (future === 'stay') {
      sid = first ? uuid() : this.st.donorId;
      const prompt = first ? `${fs.readFileSync(`${this.p.jobDir}/opening.md`, 'utf8')}\n\n${this.stepPrompt(step)}` : this.stepPrompt(step);
      started = now();
      await run({ label: `${tag}-step`, role: 'donor step', sessionArgs: first ? ['--session-id', sid] : ['--resume', sid], prompt, settingsFile, pastFile: donorTf });
    } else if (future === 'summary') {
      const c = await run({ label: `${tag}-compact`, role: 'summary: fork of the donor, /compact', sessionArgs: ['--resume', this.st.donorId, '--fork-session'], prompt: '/compact', settingsFile, pastFile: donorTf });
      sid = c.session_id;
      if (!fault() && sid) {
        if (!c.compact_boundary.length) this.log({ event: 'summary-no-compact-boundary', tag, session_id: sid });
        started = now();
        await run({ label: `${tag}-step`, role: 'summary: the step', sessionArgs: ['--resume', sid], prompt: this.stepPrompt(step), settingsFile, pastFile: c.transcript });
      }
    } else if (future === 'fresh') {
      sid = uuid();
      freshStart = this.fresh('start', this.p.donor, step, '--sid', sid);
      settingsFile = this.settings('fresh');
      started = now();
      await run({ label: `${tag}-step`, role: 'fresh: the tree\'s start', sessionArgs: ['--session-id', sid], prompt: fs.readFileSync(freshStart.prompt_file, 'utf8'), settingsFile, pastFile: null });
    } else if (future === 'empty') {
      sid = uuid();
      started = now();
      await run({ label: `${tag}-step`, role: 'empty: the step\'s prompt only', sessionArgs: ['--session-id', sid], prompt: this.stepPrompt(step), settingsFile, pastFile: null });
    }
    let goOn = false;
    let last = procs[procs.length - 1];
    if (!fault() && last && !hasReport(last.text) && sid) {
      goOn = true;
      last = await run({ label: `${tag}-goon`, role: 'go on (D10 point 3)', sessionArgs: ['--resume', sid], prompt: GO_ON, settingsFile, pastFile: last.transcript });
    }
    const ended = now();
    const f = fault();
    if (future === 'stay' && first && !f && procs[0]?.session_id) { this.st.donorId = procs[0].session_id; this.save(); }
    // records, before any restore
    const head = git(this.W, 'rev-parse', 'HEAD');
    const tSrc = sid ? findTranscript(this.W, sid) : null;
    const tDst = `${this.R}/transcripts/${tag}.jsonl`;
    fs.mkdirSync(path.dirname(tDst), { recursive: true });
    if (tSrc) { fs.copyFileSync(tSrc, tDst); const s = fs.statSync(tSrc); fs.utimesSync(tDst, s.atime, s.mtime); }
    const reportFile = `${this.R}/reports/${tag}.txt`;
    fs.mkdirSync(path.dirname(reportFile), { recursive: true });
    fs.writeFileSync(reportFile, last?.text ?? '');
    const after = this.snapshot(`after/${tag}`);
    const donorTfAfter = this.donorTranscript();
    const donorShaAfter = donorTfAfter ? fileSha(donorTfAfter) : null;
    const allCalls = procs.flatMap((p) => p.calls.filter((c) => c.source === 'transcript'));
    // the first call of the session: an assistant record's; for *summary* the compaction's own call, which has no assistant
    // record (its usage is the result line's, its time the compaction process's start)
    let firstCall = procs[0]?.calls.find((c) => c.source === 'transcript') ?? null;
    if (firstCall) firstCall = { ...firstCall, of: 'the first assistant record of the session' };
    else if (procs[0]?.calls.length) firstCall = { ...procs[0].calls[0], time: procs[0].started, of: 'the compaction call: usage from the result line, time = the process start' };
    const sinceS = donorLast && firstCall?.time ? Math.round((Date.parse(firstCall.time) - Date.parse(donorLast)) / 100) / 10 : null;
    const line = {
      donor: this.p.donor, job: this.p.job, order: this.p.order, step, point: point ?? null, future, copy,
      session_id: sid, started, ended, base_sha: base, head_sha: head,
      turn_end: f ? `fault:${f.kind}` : !last?.result ? 'no-result' : last.result.subtype !== 'success' ? `error:${last.result.subtype}` : hasReport(last.text) ? (goOn ? 'report-after-go-on' : 'report') : (goOn ? 'no-report-after-go-on' : 'no-report'),
      transcript: tSrc ? tDst : null, transcript_sha256: tSrc ? fileSha(tDst) : null, transcript_source: tSrc ? fwd(tSrc) : null,
      work_snapshot: after.dir, work_snapshot_hash: after.hash, report_file: reportFile,
      attempt, key, model: this.p.model, effort: this.p.effort, go_on_sent: goOn, fault: f,
      since_donor_last_call_s: future === 'stay' && first ? null : sinceS, donor_last_call: donorLast,
      first_call: firstCall ? { time: firstCall.time, input: firstCall.input, cache_creation: firstCall.cache_creation, cache_read: firstCall.cache_read, of: firstCall.of } : null,
      donor_transcript: future === 'stay' ? { before: donorShaBefore, after: donorShaAfter, note: 'the donor itself went on' }
        : { before: donorShaBefore, after: donorShaAfter, unchanged: donorShaBefore === donorShaAfter },
      from_snapshot: future === 'stay' ? { dir: this.st.donorState.dir, hash: this.st.donorState.hash } : { dir: from.dir, hash: from.hash },
      fresh_start: freshStart ? { packet_file: freshStart.packet_file, prompt_file: freshStart.prompt_file, prompt_sha256: fileSha(freshStart.prompt_file), head: freshStart.head } : null,
      calls_n: allCalls.length, wall_ms: procs.reduce((a, p) => a + p.wall_ms, 0), startup_ms: procs.reduce((a, p) => a + (p.startup_ms || 0), 0),
      model_ms: procs.reduce((a, p) => a + p.model_ms, 0), tool_ms: procs.reduce((a, p) => a + p.tool_ms, 0),
      processes: procs.map((p) => ({ label: p.label, role: p.role, session_id: p.session_id, started: p.started, ended: p.ended, wall_ms: p.wall_ms,
        startup_ms: p.startup_ms, model_ms: p.model_ms, tool_ms: p.tool_ms, other_ms: p.other_ms, exit: p.exit, result: p.result, stream: p.stream,
        compact_boundary: p.compact_boundary, hook_responses_n: p.hook_responses.length, hook_responses: p.hook_responses.slice(0, 5), setting_faults: p.setting_faults, slept: p.slept })),
    };
    append(`${this.R}/steps.jsonl`, line);
    this.st.current.recorded = true; this.save();
    for (const p of procs) this.writeCalls(p, { step, future, copy, attempt, phase: p.label.endsWith('-compact') ? 'compact' : p.label.endsWith('-goon') ? 'go-on' : 'step' });
    if (future !== 'stay' && donorShaBefore !== donorShaAfter) {
      this.log({ event: 'DONOR-CHANGED-BY-A-COPY', tag, before: donorShaBefore, after: donorShaAfter });
      throw new Error(`the donor's transcript changed during ${tag} (D3 point 3): stopped`);
    }
    if (f) {
      this.log({ event: 'setup-fault', tag, fault: f, note: 'D10 point 4: run again from the same point; both attempts stay in steps.jsonl' });
      if (f.stop) { this.stop(f, tag); }
      return { fault: f };
    }
    const j = this.judge(line);
    if (future === 'stay') {
      const tf = this.donorTranscript();
      const copyF = `${this.R}/donor-past/after-${step}.jsonl`;
      fs.mkdirSync(path.dirname(copyF), { recursive: true });
      fs.copyFileSync(tf, copyF);
      this.st.donorState = { ...after, step, transcriptCopy: copyF, transcriptSha: fileSha(copyF) };
    }
    this.finish(key, { tag, head, judge_exit: j.exit, turn_end: line.turn_end });
    this.say(`${tag}: ${line.turn_end}, ${allCalls.length} calls, head ${head.slice(0, 8)}, judge exit ${j.exit}${line.since_donor_last_call_s !== null ? `, ${line.since_donor_last_call_s} s after the donor's last call` : ''}`);
    return { line };
  }

  // the entries of a step boundary (D3 point 4; B-8): a fork of the donor asked the tree's question, its entries filed,
  // what was not filed sent back once and filed again; the donor's transcript the same before and after
  async unitEntries(step) {
    const key = `entries:${step}`;
    if (this.st.done[key]) return;
    const attempt = this.attempt(key, { tag: `${step}-entries-a${(this.st.attempts[key] || 0) + 1}` });
    const tag = `${step}-entries-a${attempt}`;
    this.ensureDonorState(`before ${tag}`);
    const ds = this.st.donorState;
    const donorTf = this.donorTranscript();
    const shaBefore = fileSha(donorTf);
    const donorLast = lastCallTime(donorTf);
    const ep = this.fresh('entries-prompt', this.p.donor, step);
    if (fs.existsSync(ep.file)) fs.renameSync(ep.file, ep.file.replace(/\.jsonl$/, `.replaced-${Date.now()}.jsonl`));
    const procs = [];
    const started = now();
    const p1 = await this.claude({ label: `${tag}-ask`, role: 'entries: fork of the donor', sessionArgs: ['--resume', this.st.donorId, '--fork-session'], prompt: ep.text, settingsFile: this.settings('common'), pastFile: donorTf });
    procs.push(p1);
    this.writeCalls(p1, { step, future: 'entries', copy: 0, attempt, phase: 'entries' });
    let f = this.classify(p1);
    const rec = { donor: this.p.donor, step, attempt, key, session_id: p1.session_id, started, file: ep.file, prompt_sha256: sha256(ep.text) };
    const wrote1 = fs.existsSync(ep.file);
    if (!wrote1) fs.writeFileSync(ep.file, '');
    const workTouched = dirHash(this.W) !== ds.hash;
    if (workTouched) this.restore(ds, `${tag}: the entries copy changed the work folder`);
    let filed1 = null, filed2 = null, again = null;
    if (!f) {
      filed1 = this.fresh('file', this.p.donor, step, ep.file, '--commit', ds.head, '--session', p1.session_id);
      const notFiled = (filed1.entries || []).filter((e) => !['filed', 'repeat'].includes(e.outcome));
      if (notFiled.length) {
        const file2 = ep.file.replace(/\.jsonl$/, '.again.jsonl');
        if (fs.existsSync(file2)) fs.renameSync(file2, file2.replace(/\.jsonl$/, `.replaced-${Date.now()}.jsonl`));
        const raw = fs.readFileSync(ep.file, 'utf8').split('\n').filter((l) => l.trim());
        const list = notFiled.map((e) => `- entry ${e.n}: ${raw[e.n - 1] ?? '(as written)'}\n  the store: ${e.outcome}: ${String(e.text || '').trim()}`).join('\n');
        const prompt2 = AGAIN.replace('{list}', list).replace('{file}', file2);
        const p2 = await this.claude({ label: `${tag}-again`, role: 'entries: the same fork, told what was not filed', sessionArgs: ['--resume', p1.session_id], prompt: prompt2, settingsFile: this.settings('common'), pastFile: p1.transcript });
        procs.push(p2);
        this.writeCalls(p2, { step, future: 'entries', copy: 0, attempt, phase: 'entries-again' });
        f = this.classify(p2);
        if (!fs.existsSync(file2)) fs.writeFileSync(file2, '');
        if (dirHash(this.W) !== ds.hash) this.restore(ds, `${tag}: the entries copy changed the work folder (again)`);
        if (!f) filed2 = this.fresh('file', this.p.donor, step, file2, '--commit', ds.head, '--session', p1.session_id);
        again = { file: file2, file_sha256: fileSha(file2), not_filed_sent: notFiled.length, prompt_sha256: sha256(prompt2) };
      }
    }
    const shaAfter = fileSha(this.donorTranscript());
    const firstCall = p1.calls.find((c) => c.source === 'transcript') ?? null;
    const tDst = `${this.R}/transcripts/${tag}.jsonl`;
    if (p1.transcript) { fs.mkdirSync(path.dirname(tDst), { recursive: true }); fs.copyFileSync(p1.transcript, tDst); const s = fs.statSync(p1.transcript); fs.utimesSync(tDst, s.atime, s.mtime); }
    Object.assign(rec, {
      ended: now(), wrote_file: wrote1, file_sha256: fileSha(ep.file), work_touched: workTouched,
      filed: filed1 ? { filed: filed1.filed, not_filed: filed1.not_filed, entries: (filed1.entries || []).map((e) => ({ n: e.n, outcome: e.outcome, entry: e.entry })) } : null,
      again, filed_again: filed2 ? { filed: filed2.filed, not_filed: filed2.not_filed, entries: (filed2.entries || []).map((e) => ({ n: e.n, outcome: e.outcome, entry: e.entry })) } : null,
      place_commit: ds.head, donor_transcript: { before: shaBefore, after: shaAfter, unchanged: shaBefore === shaAfter },
      since_donor_last_call_s: donorLast && firstCall?.time ? Math.round((Date.parse(firstCall.time) - Date.parse(donorLast)) / 100) / 10 : null,
      donor_last_call: donorLast, first_call: firstCall ? { time: firstCall.time, input: firstCall.input, cache_creation: firstCall.cache_creation, cache_read: firstCall.cache_read } : null,
      transcript: p1.transcript ? tDst : null, transcript_sha256: p1.transcript ? fileSha(tDst) : null, fault: f,
      processes: procs.map((p) => ({ label: p.label, session_id: p.session_id, wall_ms: p.wall_ms, model_ms: p.model_ms, tool_ms: p.tool_ms, exit: p.exit, result: p.result })),
    });
    append(`${this.R}/entries.jsonl`, rec);
    this.st.current.recorded = true; this.save();
    for (const p of procs) this.writeCalls(p, { step, future: 'entries', copy: 0, attempt, phase: p.label.endsWith('-again') ? 'entries-again' : 'entries' });
    if (shaBefore !== shaAfter) {
      this.log({ event: 'DONOR-CHANGED-BY-A-COPY', tag, before: shaBefore, after: shaAfter });
      throw new Error(`the donor's transcript changed during ${tag} (D3 point 3): stopped`);
    }
    if (f) { this.log({ event: 'setup-fault', tag, fault: f }); if (f.stop) this.stop(f, tag); return { fault: f }; }
    this.finish(key, { tag, filed: filed1?.filed ?? 0, filed_again: filed2?.filed ?? 0 });
    this.say(`${tag}: ${filed1?.filed ?? 0} filed, ${filed1?.not_filed ?? 0} not${again ? `, sent back once, ${filed2?.filed ?? 0} filed then` : ''}; donor transcript unchanged`);
    return { rec };
  }

  stop(f, tag) {
    this.save();
    const msg = `STOPPED at ${tag}: set-up fault ${f.kind} (D10 point 4). ${typeof f.detail === 'string' ? f.detail.slice(0, 300) : JSON.stringify(f.detail).slice(0, 300)}\n` +
      `Nothing is lost: run the same command again once it is cleared; the unit runs again from the same point and both attempts stay in the log.`;
    this.log({ event: 'stopped', tag, fault: f });
    const e = new Error(msg); e.stopped = true; throw e;
  }

  // a unit that faulted without stopping (a sleep) is run again at once, at most twice more
  async retry(fn) {
    for (let k = 0; k < 3; k++) { const r = await fn(); if (!r?.fault) return r; this.say(`set-up fault ${r.fault.kind}: running the unit again from the same point`); }
    throw new Error('three attempts faulted: stopped');
  }

  async main() {
    const p = this.p;
    this.init();
    this.recordUnfinished();
    keepAwake();
    try {
      await this.unitInit();
      this.writeManifestBase();
      if (!p.three && !this.st.finished) {
        // on a resume (after a crash or a reboot) the tree's daemon may be gone: start it again on the same store
        const r = spawnSync('docker', ['inspect', '-f', '{{.State.Running}}', `ctree-hook-${p.donor}`], { encoding: 'utf8' });
        if ((r.stdout || '').trim() !== 'true') {
          const s = this.fresh('setup', p.donor, '--job', p.jobDir, '--work', this.W, '--transcripts', fwd(projectsDirOf(this.W)), '--resume', 'yes');
          if (fileSha(s.settings) !== null && JSON.stringify(readJson(s.settings).hooks) !== JSON.stringify(this.st.settingsFiles.fresh.content.hooks)) throw new Error('the restarted daemon wrote other hooks than the run\'s settings file holds');
          this.log({ event: 'fresh-daemon-restarted', container: s.container });
        }
      }
      for (let i = 0; i < p.steps.length; i++) {
        const X = p.steps[i];
        const prev = i > 0 ? p.steps[i - 1] : null;
        const isPoint = p.points.includes(X);
        if (isPoint && !this.st.points[X]) {
          // the point P: the donor's state after the step before (a snapshot, its hash)
          this.ensureDonorState(`point ${X}`);
          const s = this.snapshot(`${X}`);
          this.st.points[X] = { ...s, transcriptSha: this.st.donorState.transcriptSha };
          this.save();
        }
        // (1) the entries of the boundary before X, first (cache warm; before any fresh future at X)
        if (prev && !p.three) await this.retry(() => this.unitEntries(prev));
        if (!isPoint) { await this.retry(() => this.unitFuture({ step: X, future: 'stay', copy: 0, point: null })); continue; }
        const P = this.st.points[X];
        // (2) summary copies, each from a restore of P
        for (let c = 0; c < p.copies.summary; c++) await this.retry(() => this.unitFuture({ step: X, future: 'summary', copy: c, point: X, from: P }));
        // (3) stay: the donor goes on from P; its after-snapshot is S
        await this.retry(() => this.unitFuture({ step: X, future: 'stay', copy: 0, point: X }));
        // (4) fresh and empty from a restore of P (none reads the donor's cache)
        if (!p.three) for (let c = 0; c < p.copies.fresh; c++) await this.retry(() => this.unitFuture({ step: X, future: 'fresh', copy: c, point: X, from: P }));
        for (let c = 0; c < p.copies.empty; c++) await this.retry(() => this.unitFuture({ step: X, future: 'empty', copy: c, point: X, from: P }));
        // (5) back to S before the donor's next step
        const key = `restoreS:${X}`;
        if (!this.st.done[key]) { this.restore(this.st.donorState, `after point ${X}: S`); this.finish(key, { hash: this.st.donorState.hash }); }
      }
      // the boundary after the last step run
      if (!p.three && p.steps.length) await this.retry(() => this.unitEntries(p.steps[p.steps.length - 1]));
      const jp = this.judgePending();
      this.say(`judge pending: exit ${jp.status} ${(jp.stdout || '').trim().split('\n').pop()}`);
      this.log({ event: 'done' });
      this.st.finished = now(); this.save();
      this.say(`DONE donor ${p.donor}: records in ${this.R}`);
    } finally {
      releaseAwake();
      if (!p.three && this.st?.freshSetup && this.st.finished) { try { this.fresh('teardown', p.donor); } catch (e) { this.log({ event: 'teardown-failed', error: String(e) }); } }
    }
  }
}

// ---------------- the command line ----------------
function params(o, preset = {}) {
  const root = fwd(o.root || 'C:/ctt-runs/stage0');
  const jobDir = fwd(path.resolve(o.job || preset.job));
  const jobsRoot = fwd(o['jobs-root'] || path.dirname(jobDir));
  const J = readJson(`${jobDir}/JOB.json`);
  const job = path.basename(jobDir);
  const order = o.order || preset.order;
  if (!J.orders.includes(order)) throw new Error(`order ${order} is not in ${jobDir}/JOB.json`);
  const seq = [...J.foundation, ...[...order].flatMap((L) => J.sets[L])];
  let steps = seq;
  if (o.steps) steps = o.steps.split(',');
  else if (o.upto || preset.upto) steps = seq.slice(0, seq.indexOf(o.upto || preset.upto) + 1);
  if (!steps.length || steps.some((s, k) => seq[k] !== s)) throw new Error(`steps must be a prefix of the order's sequence ${seq.join(',')}`);
  const pts = Array.isArray(J.points) ? J.points : (J.points?.[order] || []);
  const points = (o.points ? o.points.split(',') : preset.points || pts).filter((s) => steps.includes(s));
  if (points.some((s) => steps.indexOf(s) < 1)) throw new Error('a point must come after at least one step');
  const copies = { summary: Number(o.summary ?? 2), fresh: Number(o.fresh ?? 2), empty: Number(o.empty ?? 1) };
  const three = !!o.three;
  if (three) copies.fresh = 0;
  return { donor: o.donor, root, jobDir, jobsRoot, job, order, steps, points, copies, three, model: o.model || 'claude-opus-5-5',
    effort: o.effort || 'high', autocompact: o.autocompact || '400000', processTimeoutMin: Number(o['process-timeout-min'] || 90), jobId: J.id };
}

async function cli() {
  const o = parseArgs(process.argv.slice(2));
  const cmd = o._[0];
  if (!o.donor || !/^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/.test(o.donor)) { console.error('a --donor name (letters, digits, . _ -) is needed'); process.exit(3); }
  if (cmd === 'status' || cmd === 'judge-pending') {
    const root = fwd(o.root || 'C:/ctt-runs/stage0');
    const sf = `${root}/runs/${o.donor}/state.json`;
    if (!fs.existsSync(sf)) { console.error(`no state at ${sf}`); process.exit(3); }
    const st = readJson(sf);
    if (cmd === 'status') { console.log(JSON.stringify({ params: st.params, donorId: st.donorId, current: st.current, done: Object.keys(st.done), attempts: st.attempts, finished: st.finished ?? null }, null, 1)); return; }
    const r = new Run(st.params);
    const jp = r.judgePending();
    process.stdout.write(jp.stdout || ''); process.exit(jp.status ?? 2);
  }
  let p;
  if (cmd === 'shakedown') p = params(o, { job: path.join(TESTER, 'jobs', 'job1'), order: 'ABC', upto: 'A3', points: ['A3'] });
  else if (cmd === 'run') p = params(o);
  else { console.error('usage: run | shakedown | status | judge-pending (see the head of this file)'); process.exit(3); }
  const lock = `${p.root}/runs/${p.donor}/runner.lock`;
  fs.mkdirSync(path.dirname(lock), { recursive: true });
  if (fs.existsSync(lock)) {
    const pid = Number(fs.readFileSync(lock, 'utf8'));
    let alive = false; try { process.kill(pid, 0); alive = true; } catch { /* gone */ }
    if (alive) { console.error(`another runner (pid ${pid}) holds ${lock}`); process.exit(3); }
  }
  fs.writeFileSync(lock, String(process.pid));
  const run = new Run(p);
  try { await run.main(); process.exitCode = 0; } catch (e) {
    run.log?.({ event: e.stopped ? 'stopped' : 'runner-crash', error: String(e.stack || e) });
    console.error(e.stopped ? e.message : `RUNNER CRASH (a set-up fault, D10 point 4; run the same command again): ${e.stack || e}`);
    process.exitCode = e.stopped ? 4 : 5;
  } finally { try { fs.rmSync(lock); } catch { /* gone */ } }
}
if (process.argv[1] && fwd(path.resolve(process.argv[1])) === fwd(fileURLToPath(import.meta.url))) cli();
export { Run };

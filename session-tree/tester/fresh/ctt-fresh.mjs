#!/usr/bin/env node
// The runner's calls into the repaired tree for the *fresh* future (unit FR). RUNNER-CALLS.md has each call, its
// inputs and outputs. Every call prints one JSON object on stdout and exits 0, or prints {"error"} and exits 1.
//   node ctt-fresh.mjs setup <donor> --job <job dir> [--work <dir>] [--transcripts <dir>] [--opening <file>]
//   node ctt-fresh.mjs entries-prompt <donor> <step>
//   node ctt-fresh.mjs file <donor> <step> <entry file> [--commit <sha>] [--session <copy session id>]
//   node ctt-fresh.mjs start <donor> <step> [--sid <uuid>] [--prompt <file>]
//   node ctt-fresh.mjs teardown <donor>
// Environment: CTT_BASE (default C:/ctt-runs/stage0), CTT_IMAGE (default d2-embed-gpu:4), CTT_SH (default sh).
import { spawnSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, isAbsolute, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { toDaemon } from './pathmap.mjs';

const fwd = (p) => resolve(p).replace(/\\/g, '/');
const HERE = fwd(dirname(fileURLToPath(import.meta.url)));
const CODE = `${HERE}/tree`;
const BASE = fwd(process.env.CTT_BASE || 'C:/ctt-runs/stage0');
const IMAGE = process.env.CTT_IMAGE || 'd2-embed-gpu:4';
const SH = process.env.CTT_SH || 'sh';
const D = (p) => toDaemon(fwd(p));                     // host C:/a/b -> daemon /c/a/b
const CTREE = `${D(CODE)}/research-tree/build/ctree`;
const PYPATH = `${D(CODE)}/research-tree/build/model2:${CTREE}`;
const COMPACT_VARS = ['DISABLE_COMPACT', 'DISABLE_AUTO_COMPACT', 'CLAUDE_CODE_AUTO_COMPACT_WINDOW',
  'CLAUDE_AUTOCOMPACT_PCT_OVERRIDE', 'CLAUDE_CODE_BLOCKING_LIMIT_OVERRIDE'];   // her window/arms.py, stock arm
const NEVER = '(?!x)x';                                 // a boundary no subject matches: places are the runner's

const fail = (m) => { process.stdout.write(JSON.stringify({ error: m }) + '\n'); process.exit(1); };
const out = (o) => process.stdout.write(JSON.stringify(o, null, 1) + '\n');
const sleep = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
const okName = (s, what) => (/^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/.test(s || '') ? s : fail(`bad ${what}: ${s}`));
const home = (donor) => `${BASE}/tree/${donor}`;
const container = (donor) => `ctree-hook-${donor}`;
const readJson = (p) => JSON.parse(readFileSync(p, 'utf8'));
const lines = (p) => (existsSync(p) ? readFileSync(p, 'utf8').split('\n').filter((x) => x.trim()).map((x) => JSON.parse(x)) : []);

function run(cmd, args, opt = {}) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', maxBuffer: 64 << 20, ...opt,
    env: { ...process.env, MSYS_NO_PATHCONV: '1', ...(opt.env || {}) } });
  if (r.error) fail(`${cmd}: ${r.error.message}`);
  return r;
}
function git(dir, ...a) {
  const r = run('git', ['-C', dir, ...a]);
  return r.status === 0 ? r.stdout.trim() : null;
}
function insideWorkTree(p) {
  for (let q = fwd(p); ; q = dirname(q)) {
    if (existsSync(q)) return git(q, 'rev-parse', '--show-toplevel');
    if (dirname(q) === q) return null;
  }
}

function opts(argv) {
  const pos = [], o = {};
  for (let i = 0; i < argv.length; i++) {
    if (argv[i].startsWith('--')) o[argv[i].slice(2)] = argv[++i];
    else pos.push(argv[i]);
  }
  return [pos, o];
}

function meta(donor) {
  const p = `${home(donor)}/meta.json`;
  if (!existsSync(p)) fail(`no set-up for donor ${donor} (run setup first)`);
  return readJson(p);
}

// a python snippet in a one-off container with the network off (map building, store creation)
function py(m, code, rw = []) {
  const mounts = [[CODE, true], [m.work, true], [m.home, false], ...rw];
  const args = ['run', '--rm', '--network', 'none', '--entrypoint', 'python'];
  for (const [src, ro] of mounts) args.push('--mount', `type=bind,source=${src},target=${D(src)}${ro ? ',readonly' : ''}`);
  args.push('-e', `PYTHONPATH=${PYPATH}`, '-e', 'PYTHONDONTWRITEBYTECODE=1', '-e', `CTREE_MAPS_DIR=${D(m.home)}/maps`,
    '-w', CTREE, IMAGE, '-c', code);
  const r = run('docker', args);
  if (r.status !== 0) fail(`python in the image: ${(r.stderr || r.stdout).slice(-800)}`);
  return r.stdout.trim();
}

// the same in the daemon (its store, its maps)
function pyd(m, args) {
  const r = run('docker', ['exec', '-w', CTREE, m.container, 'python', ...args]);
  if (r.status !== 0) fail(`python in the daemon: ${(r.stderr || r.stdout).slice(-800)}`);
  return r.stdout.trim();
}

function mapAt(m, sha, inDaemon) {
  const code = `import maps.core as c; print(c.map_at(${JSON.stringify(D(m.work))}, ${JSON.stringify(sha)}))`;
  return inDaemon ? pyd(m, ['-c', code]) : py(m, code);
}

function hookCmd(m, which) {
  const pm = `node "${HERE}/pathmap.mjs"`;
  if (which === 'bridge') {
    return `${pm} in | MSYS_NO_PATHCONV=1 CTREE_HOOK_DAEMON=${m.container} sh ${CTREE}/hook/bridge.sh | ${pm} out`;
  }
  return `MSYS_NO_PATHCONV=1 CTREE_HOOK_DAEMON=${m.container} sh ${CTREE}/hook/ctree.sh`;
}

// ctree.sh from Git Bash, as a session would run it (her script, unchanged)
function ctree(m, args, input) {
  const r = run(SH, [`${CTREE}/hook/ctree.sh`, ...args], { input: input ?? '', env: { CTREE_HOOK_DAEMON: m.container } });
  return { code: r.status, out: (r.stdout || '').trim(), err: (r.stderr || '').trim() };
}

function setup(donor, o) {
  okName(donor, 'donor');
  if (!o.job) fail('setup needs --job <job dir> (opening.md and prompts/ are read from it)');
  const job = fwd(o.job);
  const work = fwd(o.work || `${BASE}/work/${donor}`);
  const h = home(donor);
  if (!git(work, 'rev-parse', 'HEAD')) fail(`no git repository with a commit at ${work}`);
  const top = insideWorkTree(h);
  if (top) fail(`the store home ${h} is inside the work tree ${top}`);
  if ((h + '/').startsWith(work + '/') || (work + '/').startsWith(h + '/')) fail('store home and work folder overlap');
  const opening = fwd(o.opening || `${job}/opening.md`);
  if (!existsSync(opening)) fail(`no opening instructions at ${opening}`);
  const transcripts = o.transcripts ? fwd(o.transcripts) : null;
  if (transcripts) mkdirSync(transcripts, { recursive: true });
  const held = `${h}/store/journal.jsonl`;
  if (existsSync(held) && readFileSync(held, 'utf8').trim() && o.resume === undefined) {
    fail(`the store at ${held} already holds records: a new donor needs a new home (or pass --resume yes to restart this donor's daemon on it)`);
  }
  for (const d of ['store', 'log', 'maps', 'starts']) mkdirSync(`${h}/${d}`, { recursive: true });
  copyFileSync(opening, `${h}/store/opening.md`);      // the store holds the opening instructions (plan D5 point 2)
  const m = { donor, job, work, home: h, container: container(donor), image: IMAGE, transcripts,
    config: `${h}/config.json`, code: CODE, base: git(work, 'rev-parse', 'HEAD') };
  const got = py(m, ['from store.journal import JournalStore', `j = JournalStore(${JSON.stringify(D(h) + '/store')}, create=True)`,
    'print(j.path)', 'import maps.core as c', `print(c.map_at(${JSON.stringify(D(work))}, ${JSON.stringify(m.base)}))`].join('\n'));
  const [store, map] = got.split('\n').slice(-2);
  const cfg = { root: D(work), map, store, store_loader: 'store.journal:JournalStore.load', log_dir: `${D(h)}/log`,
    checks: `${D(h)}/store/checks.jsonl`, state: `${D(h)}/state.json`, arm: 'tested', boundary: NEVER,
    cli: hookCmd(m, 'ctree'), witness_run: false, freeze: true, handover_chars: 9000, line: null,
    opening: `${D(h)}/store/opening.md` };
  writeFileSync(m.config, JSON.stringify(cfg, null, 1));
  writeFileSync(`${h}/state.json`, JSON.stringify({ job: readJob(job).id, run: donor, places: [], next: [] }, null, 1));
  const hook = (matcher) => ({ ...(matcher ? { matcher } : {}), hooks: [{ type: 'command', timeout: 30, command: hookCmd(m, 'bridge') }] });
  const settings = { hooks: { PreToolUse: [hook('Read|Edit|MultiEdit|Write|NotebookEdit|Bash|Grep|Glob')],
    UserPromptSubmit: [hook()], PostToolUseFailure: [hook()] } };   // her template, NOTES-1.2.md:96-108
  writeFileSync(`${h}/settings.json`, JSON.stringify(settings, null, 1));
  m.settings = `${h}/settings.json`;
  run('docker', ['rm', '-f', m.container]);
  const mounts = [[CODE, true], [work, true], [h, false], ...(transcripts ? [[transcripts, true]] : [])];
  const args = ['run', '-d', '--name', m.container, '--network', 'none', '--memory', '2g', '--memory-swap', '2g',
    '--entrypoint', 'python'];
  for (const [src, ro] of mounts) args.push('--mount', `type=bind,source=${src},target=${D(src)}${ro ? ',readonly' : ''}`);
  args.push('-e', `PYTHONPATH=${PYPATH}`, '-e', 'PYTHONDONTWRITEBYTECODE=1', '-e', `CTREE_HOOK_CONFIG=${D(m.config)}`,
    '-e', `CTREE_MAPS_DIR=${D(h)}/maps`, '-w', '/', IMAGE, '-m', 'hook.server');
  const r = run('docker', args);
  if (r.status !== 0) fail(`daemon: ${r.stderr.slice(-800)}`);
  let ready = '';
  for (let i = 0; i < 240 && !ready; i++) {
    const l = run('docker', ['logs', m.container]);
    ready = ((l.stdout || '') + (l.stderr || '')).split('\n').find((x) => x.startsWith('ready')) || '';
    if (!ready) {
      if (run('docker', ['inspect', '-f', '{{.State.Running}}', m.container]).stdout.trim() !== 'true') {
        fail(`the daemon stopped: ${(l.stdout + l.stderr).slice(-800)}`);
      }
      sleep(500);
    }
  }
  if (!ready) fail('the daemon did not print ready in 120 s');
  writeFileSync(`${h}/meta.json`, JSON.stringify(m, null, 1));
  out({ donor, container: m.container, ready, home: h, store: `${h}/store/journal.jsonl`, config: m.config,
    settings: m.settings, work, base: m.base, image: IMAGE, opening: `${h}/store/opening.md` });
}

function readJob(job) {
  const p = `${job}/JOB.json`;
  return existsSync(p) ? readJson(p) : { id: job.split('/').pop() };
}

function title(m, step) {
  const p = `${m.job}/prompts/${step}.md`;
  if (!existsSync(p)) return null;
  return readFileSync(p, 'utf8').split('\n').map((x) => x.trim()).find(Boolean) || null;
}

const ENTRIES_PROMPT = `[session tree] Step {step} is finished. Before anything else, write down what the next session needs to know about it, for a new session that will carry on this job without your conversation: one claim per entry, one line each, the detail in \`body\`. Write what you checked or decided, not what you hope.

Write only what holds of the repository as it is now and of the job's rules: decisions with their reason, findings, conventions, traps, dead ends, open questions. Do not write what happened in this conversation (what you ran, whether something passed for you, what you were about to do): the next session cannot see this conversation, and such a line is not true for it.

Use your Write tool once, to write all the entries to this file, one JSON object per line, outside the repository:

  {file}

Each line is one entry, like this:

  {"kind": "finding", "claim": "one line", "body": "the detail", "places": ["path/or/folder/"], "handles": [["ident", "a_name"]], "trace": ["path/file.js#span-id"]}

kind is one of: decision, finding, dead_end, open_question, convention, fact, defect, trap. \`places\` and \`trace\` must name files or folders of this repository; \`handles\` and \`trace\` may be left out. Do not change, add or commit any file of the repository, and run no command: write the one file and stop. If there is nothing the next session needs, write the file empty.`;

function entriesPrompt(donor, step) {
  okName(donor, 'donor'); okName(step, 'step');
  const file = `${BASE}/runs/${donor}/entries/${step}.jsonl`;
  mkdirSync(dirname(file), { recursive: true });
  out({ donor, step, file, text: ENTRIES_PROMPT.replace('{step}', step).replace('{file}', file) });
}

function parseEntries(p) {
  const raw = readFileSync(p, 'utf8').trim();
  if (!raw) return [];
  try {
    const v = JSON.parse(raw);
    return Array.isArray(v) ? v.map((x) => JSON.stringify(x)) : [JSON.stringify(v)];
  } catch { return raw.split('\n').map((x) => x.trim()).filter(Boolean); }   // one object per line (not checked here)
}

function file(donor, step, entryFile, o) {
  const m = meta(okName(donor, 'donor'));
  okName(step, 'step');
  if (!entryFile || !existsSync(entryFile)) fail(`no entry file ${entryFile}`);
  const top = insideWorkTree(dirname(fwd(entryFile)));
  if (top) fail(`the entry file lies inside the work tree ${top}`);
  const commit = o.commit || git(m.work, 'rev-parse', 'HEAD');
  const session = o.session || `copy-${step}`;
  const pl = ctree(m, ['place', step, commit, session]);
  if (pl.code !== 0) fail(`place: ${pl.out} ${pl.err}`);
  const sent = parseEntries(entryFile).map((line, n) => {
    const r = ctree(m, ['file'], line);
    const pid = (r.out.match(/^pending (p\d+)/) || [])[1] || null;
    return { n: n + 1, pid, code: r.code, reply: r.out };
  });
  const w = ctree(m, ['wait']);
  if (w.code !== 0) fail(`wait: ${w.out}`);
  const done = Object.fromEntries(lines(`${m.home}/log/pending.jsonl`).filter((r) => r.done).map((r) => [r.done, r]));
  const entries = sent.map((s) => {
    const d = s.pid && done[s.pid];
    return d ? { n: s.n, pid: s.pid, outcome: d.outcome, entry: d.entry, state: d.state, text: d.text }
      : { n: s.n, pid: s.pid, outcome: s.pid ? 'pending' : 'refused', entry: null, state: null, text: s.reply };
  });
  const landing = lines(`${m.home}/log/landing.jsonl`).filter((r) => r.place === step).pop() || null;
  out({ donor, step, commit, session, place: pl.out, entries, landing,
    filed: entries.filter((e) => e.outcome === 'filed').length,
    not_filed: entries.filter((e) => !['filed', 'repeat'].includes(e.outcome)).length });
}

function state(m, step) {
  const places = lines(`${m.home}/log/places.jsonl`);
  const filings = lines(`${m.home}/log/filings.jsonl`);
  const order = [];
  const last = {};
  for (const p of places) { if (!(p.place in last)) order.push(p.place); last[p.place] = p.commit; }
  const done = order.filter((id) => id !== step).map((id) => ({
    id, status: 'done', commit: last[id], builds: title(m, id),
    entries: [...new Set(filings.filter((f) => f.place === id && f.entry && ['filed', 'repeat'].includes(f.outcome)).map((f) => f.entry))],
  }));
  return { job: readJob(m.job).id, run: m.donor, places: [...done, { id: step, status: 'open', builds: title(m, step), entries: [] }],
    next: [step] };
}

function start(donor, step, o) {
  const m = meta(okName(donor, 'donor'));
  okName(step, 'step');
  const sid = o.sid || randomUUID();
  if (!/^[0-9a-f-]{36}$/.test(sid)) fail('--sid must be a uuid (the platform\'s --session-id)');
  const promptFile = fwd(o.prompt || `${m.job}/prompts/${step}.md`);
  if (!existsSync(promptFile)) fail(`no prompt ${promptFile}`);
  const st = state(m, step);
  writeFileSync(`${m.home}/state.json`, JSON.stringify(st, null, 1));
  const head = git(m.work, 'rev-parse', 'HEAD');
  const cfg = readJson(m.config);
  cfg.map = mapAt(m, head, true);                     // the map of the commit the window starts from
  writeFileSync(m.config, JSON.stringify(cfg, null, 1));
  const pk = `${m.home}/starts/${step}-${sid}.packet.md`;
  const summary = JSON.parse(pyd(m, ['-m', 'window.packet', '--config', D(m.config), '--sid', sid, '--out', D(pk)]).split('\n').pop());
  const prompt = readFileSync(pk, 'utf8') + '\n\n' + readFileSync(promptFile, 'utf8');
  const pf = `${m.home}/starts/${step}-${sid}.prompt.md`;
  writeFileSync(pf, prompt);
  out({ donor, step, sid, head, prompt_file: pf, packet_file: pk, packet: summary, state: st,
    settings_file: m.settings, env_unset: COMPACT_VARS, env_set: {},
    args: ['--session-id', sid, '--settings', m.settings], cwd: m.work,
    note: 'prompt_file is the whole first prompt: opening, the tree\'s packet, the step\'s prompt; the env is the runner\'s own less env_unset' });
}

function teardown(donor) {
  const m = meta(okName(donor, 'donor'));
  const r = run('docker', ['rm', '-f', m.container]);
  out({ donor, container: m.container, removed: r.status === 0, kept: m.home });
}

const [cmd, ...rest] = process.argv.slice(2);
const [pos, o] = opts(rest);
if (cmd === 'setup') setup(pos[0], o);
else if (cmd === 'entries-prompt') entriesPrompt(pos[0], pos[1]);
else if (cmd === 'file') file(pos[0], pos[1], pos[2], o);
else if (cmd === 'start') start(pos[0], pos[1], o);
else if (cmd === 'teardown') teardown(pos[0]);
else fail('usage: setup | entries-prompt | file | start | teardown (see the head of this file)');

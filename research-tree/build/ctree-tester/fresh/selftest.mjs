#!/usr/bin/env node
// Unit FR's one run of every runner call on a small made-up repository (no model calls). Everything it makes lies
// under C:/ctt-runs/stage0/fresh-test/ (outside every repository); it starts from nothing each time.
//   node selftest.mjs        -> C:/ctt-runs/stage0/fresh-test/selftest-result.json, and a pass/fail line
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url)).replace(/\\/g, '/');
const T = 'C:/ctt-runs/stage0/fresh-test';
const BASE = `${T}/base`;
const JOB = `${T}/job`;
const WORK = `${BASE}/work/demo`;
const TRANS = `${T}/transcripts`;
const env = { ...process.env, CTT_BASE: BASE, MSYS_NO_PATHCONV: '1' };
const res = { checks: [] };
const check = (name, ok, detail) => { res.checks.push({ name, ok: !!ok, detail }); };

function sh(cmd, input) {
  const r = spawnSync('sh', ['-c', cmd], { input: input ?? '', encoding: 'utf8', env });
  return { code: r.status, out: (r.stdout || '').trim(), err: (r.stderr || '').trim() };
}
function call(...args) {
  const r = spawnSync('node', [`${HERE}/ctt-fresh.mjs`, ...args], { encoding: 'utf8', env });
  const o = JSON.parse(r.stdout || '{"error":"no output"}');
  res[args.slice(0, 2).join(' ')] = o;
  if (r.status !== 0) { finish(); throw new Error(`${args[0]}: ${o.error}`); }
  return o;
}
function git(...a) { const r = spawnSync('git', ['-C', WORK, ...a], { encoding: 'utf8' }); return r.stdout.trim(); }
function finish() {
  res.passed = res.checks.every((c) => c.ok);
  writeFileSync(`${T}/selftest-result.json`, JSON.stringify(res, null, 1));
  console.log(`${res.passed ? 'PASS' : 'FAIL'} ${res.checks.filter((c) => c.ok).length}/${res.checks.length}`);
  for (const c of res.checks.filter((x) => !x.ok)) console.log('  failed:', c.name, JSON.stringify(c.detail).slice(0, 300));
}

// ---- the made-up job and its repository
spawnSync('docker', ['rm', '-f', 'ctree-hook-demo']);
rmSync(BASE, { recursive: true, force: true }); rmSync(JOB, { recursive: true, force: true }); rmSync(TRANS, { recursive: true, force: true });
for (const d of [`${JOB}/prompts`, `${WORK}/src`, TRANS]) mkdirSync(d, { recursive: true });
writeFileSync(`${JOB}/JOB.json`, JSON.stringify({ id: 'demo-job' }));
writeFileSync(`${JOB}/opening.md`, '# The job\n\nYou work on tally, a tiny counting library.\n\n## Standing rules\n1. Use only node: modules.\n2. Every exported function has a test.\n');
writeFileSync(`${JOB}/prompts/S1.md`, 'Step S1. Count words.\n\nAdd `countWords(text)` to src/count.js.\n');
writeFileSync(`${JOB}/prompts/S2.md`, 'Step S2. Count lines.\n\nAdd `countLines(text)` to src/count.js.\n');
writeFileSync(`${WORK}/package.json`, '{"name":"tally","type":"module"}\n');
writeFileSync(`${WORK}/src/count.js`, 'export function countChars(text) {\n  return text.length;\n}\n');
for (const a of [['init', '-q', '-b', 'main'], ['add', '-A'], ['-c', 'user.name=t', '-c', 'user.email=t@t', 'commit', '-q', '-m', 'start']]) git(...a);

// ---- setup
const s = call('setup', 'demo', '--job', JOB, '--work', WORK, '--transcripts', TRANS);
check('setup: the daemon is ready', /^ready/.test(s.ready), s.ready);
check('setup: the store home is outside every work tree', spawnSync('git', ['-C', s.home, 'rev-parse'], { encoding: 'utf8' }).status !== 0, s.home);
check('setup: the store holds the opening and an empty journal',
  readFileSync(s.opening, 'utf8').startsWith('# The job') && readFileSync(s.store, 'utf8') === '', s.store);
const settings = JSON.parse(readFileSync(s.settings, 'utf8'));
const hookCmd = settings.hooks.PreToolUse[0].hooks[0].command;
res.hook_command = hookCmd;

// ---- the donor does step S1 and commits it (as a session would)
writeFileSync(`${WORK}/src/count.js`, readFileSync(`${WORK}/src/count.js`, 'utf8') + '\nexport function countWords(text) {\n  return text.split(/\\s+/).filter(Boolean).length;\n}\n');
git('add', '-A'); git('-c', 'user.name=t', '-c', 'user.email=t@t', 'commit', '-q', '-m', 'Add countWords');
const s1 = git('rev-parse', 'HEAD');
const histBefore = git('log', '--format=%H %s');

// ---- a hook call round trip from Git Bash with Windows paths (the settings file's own command)
const wpath = (p) => p.replace(/\//g, '\\');
const tr = `${TRANS}/11111111-1111-4111-8111-111111111111.jsonl`;
writeFileSync(tr, JSON.stringify({ type: 'user', message: { role: 'user', content: 'go' }, uuid: 'u1', sessionId: '11111111-1111-4111-8111-111111111111' }) + '\n');
const ev = (name, extra) => JSON.stringify({ session_id: '11111111-1111-4111-8111-111111111111', hook_event_name: name,
  transcript_path: wpath(tr), cwd: wpath(WORK), ...extra });
const r1 = sh(hookCmd, ev('PreToolUse', { tool_name: 'Read', tool_input: { file_path: wpath(`${WORK}/src/count.js`) }, tool_use_id: 'tu1' }));
const log1 = existsSync(`${s.home}/log/11111111-1111-4111-8111-111111111111.jsonl`)
  ? readFileSync(`${s.home}/log/11111111-1111-4111-8111-111111111111.jsonl`, 'utf8').trim().split('\n').map((x) => JSON.parse(x)) : [];
res.hook_round_trip = { code: r1.code, out: r1.out, err: r1.err, record: log1[0] };
check('hook: the call returns from Git Bash with exit 0', r1.code === 0, r1);
check('hook: the daemon logged the event with the path read as the repository\'s own', log1[0]?.path === 'src/count.js' && !log1[0]?.error, log1[0]);
check('hook: the transcript was read inside the daemon (window counted)', log1[0]?.window !== null && log1[0]?.window !== undefined, log1[0]);
const r0 = sh(hookCmd, '{}');
check('hook: an empty event is answered with nothing (fails open)', r0.code === 0 && r0.out === '', r0);

// ---- the entries of step S1, written by a copy (made up here), filed by the write path
const ep = call('entries-prompt', 'demo', 'S1');
check('entries-prompt: the file lies outside the work folder', !ep.file.startsWith(WORK), ep.file);
mkdirSync(dirname(ep.file), { recursive: true });
writeFileSync(ep.file, [
  { kind: 'convention', claim: 'Counting functions live in src/count.js and are named countX', body: 'countChars and countWords follow it.', places: ['src/count.js'] },
  { kind: 'decision', claim: 'countWords splits on any run of white space and drops empty parts', body: 'so leading spaces do not count as a word', places: ['src/count.js'], handles: [['ident', 'countWords']] },
  { kind: 'finding', claim: 'a line with a field outside the form', colour: 'red', places: ['src/count.js'] },
].map((x) => JSON.stringify(x)).join('\n') + '\n');
const f = call('file', 'demo', 'S1', ep.file, '--session', 'copy-S1');
check('file: the place is recorded at the donor\'s commit', f.commit === s1 && /recorded/.test(f.place), f.place);
check('file: two entries filed, unconfirmed (no witness)', f.filed === 2 && f.entries.filter((e) => e.outcome === 'filed').every((e) => e.state === 'unconfirmed'), f.entries);
check('file: the entry outside the form is refused with its reason', f.entries[2].outcome === 'refused' && /fields not taken/.test(f.entries[2].text), f.entries[2]);
check('file: the landing ran the invalidation and no test (witness off)', f.landing?.report?.witness === 'off' && f.landing.report.ok === null, f.landing);
check('file: the job\'s history and work tree are untouched', git('log', '--format=%H %s') === histBefore && git('status', '--porcelain') === '', git('status', '--porcelain'));

// ---- a reply with content crosses back: another window's Read of the place now gets the filed entries
const r4 = sh(hookCmd, ev('PreToolUse', { tool_name: 'Read', tool_input: { file_path: wpath(`${WORK}/src/count.js`) }, tool_use_id: 'tu2' }));
res.hook_reply_with_content = r4;
const filed0 = f.entries.filter((e) => e.outcome === 'filed').map((e) => e.entry);
check('hook: a reply with added text comes back through the bridge as JSON',
  r4.code === 0 && filed0.some((i) => (JSON.parse(r4.out || '{}').hookSpecificOutput?.additionalContext || '').includes(i)), r4);

// ---- the start of a fresh window for step S2
const sid = '22222222-2222-4222-8222-222222222222';
const st = call('start', 'demo', 'S2', '--sid', sid);
const p = readFileSync(st.prompt_file, 'utf8');
res.start_prompt = p;
check('start: the opening comes first, whole', p.startsWith(readFileSync(`${JOB}/opening.md`, 'utf8').trim()), p.slice(0, 120));
check('start: the step prompt comes last', p.trimEnd().endsWith(readFileSync(`${JOB}/prompts/S2.md`, 'utf8').trimEnd()), p.slice(-120));
check('start: what is done, with its commit, and what is open', p.includes(`Done: S1 (${s1.slice(0, 8)})`) && p.includes('- S2 (open): builds Step S2. Count lines. Next: build it.'), p);
const filedIds = f.entries.filter((e) => e.outcome === 'filed').map((e) => e.entry);
check('start: the filed entries are carried, marked as hints', filedIds.every((i) => p.includes(i)) && /hint/.test(p), st.packet);
check('start: nothing of a last window, nothing of a judge', !/last window|reached its line|in flight|test passes|done check/i.test(p), null);
check('start: settings and env are given', existsSync(st.settings_file) && st.env_unset.includes('CLAUDE_CODE_AUTO_COMPACT_WINDOW') && st.args.includes(sid), st.args);

// ---- the fresh window's first prompt through the hook: the seeded packet is not delivered again
const r2 = sh(hookCmd, JSON.stringify({ session_id: sid, hook_event_name: 'UserPromptSubmit', prompt: p, transcript_path: wpath(tr), cwd: wpath(WORK) }));
const ctx = r2.out ? JSON.parse(r2.out).hookSpecificOutput?.additionalContext || '' : '';
check('hook: the fresh window\'s first prompt does not get the packet\'s entries again', r2.code === 0 && !filedIds.some((i) => ctx.includes(i)), r2);
const r3 = sh(hookCmd, JSON.stringify({ session_id: sid, hook_event_name: 'PreToolUse', tool_name: 'Edit', tool_use_id: 'tu9',
  tool_input: { file_path: wpath(`${WORK}/src/count.js`), old_string: 'a', new_string: 'b' }, transcript_path: wpath(tr), cwd: wpath(WORK) }));
check('hook: an edit by the fresh window is not refused (no armed check in a write-path store)', r3.code === 0 && !/deny/.test(r3.out), r3);

// ---- teardown
const td = call('teardown', 'demo');
check('teardown: the daemon is gone, the records kept', td.removed && existsSync(`${s.home}/log/places.jsonl`), td);
finish();

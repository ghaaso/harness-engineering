// The expected values of unit_gate/tests.rs, from the JavaScript hook (never from the Rust). Run:
//   node <this file> [<unit-gate.mjs>] > <this folder>/oracle.json
// The hook defaults to the main checkout's .claude/hooks/unit-gate.mjs (the copy of a unit does not hold it).
// It builds the inputs of the 16 cases of .claude/hooks/unit-gate.test.mjs, in the same order and with the same
// fixtures, except that tool_use_ids are numbered only (no clock in them). Each run records exit code and standard
// error, with the fixture's folder (lower case, forward slashes) written as {fx}; two cases add facts read back
// from the hook's log. tests.rs builds the same inputs and compares its program's runs with these.
import { spawnSync, execFileSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, copyFileSync, writeFileSync, readFileSync, rmSync, utimesSync, appendFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const HOOK = process.argv[2] || 'C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/unit-gate.mjs';
const made = [];
const MIN = 60000;
const SID = 'd6598278-1111-2222-3333-444455556666';
const OTHER = 'aaaabbbb-1111-2222-3333-444455556666';
const fwd = (p) => p.replace(/\\/g, '/');
const out = { tests: {}, facts: {} };
let cur = null;
const begin = (name) => { cur = out.tests[name] = []; };

const ROWS = {
  'A-gate': { unit: 'A-gate', phase: 'A', level: 'A', kind: 'build-invariant', model: 'opus', needs: [], expected_M: 5, limit_M: 6.5, calls: 80, skills: [] },
  'A-lanes': { unit: 'A-lanes', phase: 'A', level: 'A', kind: 'build-invariant', model: 'opus', needs: [], expected_M: 5, limit_M: 6.5, calls: 80, skills: [] },
  base: { unit: 'base', phase: 'B', level: 1, kind: 'run', model: 'sonnet', needs: [], expected_M: 1, limit_M: 1.3, calls: 20, skills: [] },
  relay: { unit: 'relay', phase: 'B', level: 1, kind: 'build-invariant', model: 'opus', needs: ['base', 'probe'], expected_M: 5.2, limit_M: 6.8, calls: 80,
    skills: ['R', 'M'], plan_rows: ['1.3'], files: ['docs/program/monitor/round9/rust/'], lane: 'Rust L1' },
  pic: { unit: 'pic', phase: 'B', level: 2, kind: 'build', model: 'sonnet', needs: ['A-lanes'], expected_M: 3, limit_M: 3.9, calls: 60, skills: ['R', 'N'] },
};

function fixture({ session = 'd6598278', rows = ROWS, plan = true } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'unit-gate-'));
  made.push(dir);
  const r = join(dir, 'repo');
  mkdirSync(join(r, '.claude', 'hooks'), { recursive: true });
  copyFileSync(HOOK, join(r, '.claude', 'hooks', 'unit-gate.mjs'));
  const b = join(r, 'research-tree', 'build');
  mkdirSync(join(b, 'rust-handback'), { recursive: true });
  if (plan) {
    mkdirSync(join(b, 'rust-plan'), { recursive: true });
    for (const [u, row] of Object.entries(rows)) writeFileSync(join(b, 'rust-plan', `${u}.json`), JSON.stringify(row, null, 1));
  }
  writeFileSync(join(b, 'RUST-TOP-STATE.md'), `# Top state\n\nSession ${session}, kind orchestrate\n\n- Session 5fad4d6f at its window line\n`);
  const units = join(dir, 'rust-work', 'units');
  mkdirSync(units, { recursive: true });
  mkdirSync(join(r, '.harness'), { recursive: true });
  writeFileSync(join(r, '.harness', 'kit.json'), JSON.stringify({ copies_dir: fwd(units), landing_branch: 'build', unit_prefix: 'u/' }));
  const proj = join(dir, 'proj');
  const sub = join(proj, SID, 'subagents');
  mkdirSync(sub, { recursive: true });
  writeFileSync(join(proj, `${SID}.jsonl`), '{}\n');
  return { dir, r, b, units, proj, sub, hook: join(r, '.claude', 'hooks', 'unit-gate.mjs'), log: join(r, '.claude', 'logs', 'unit-gate.jsonl'), seq: 0 };
}
function helper(fx, id, { desc, finished = false, parent = null, ago = 0.2 } = {}) {
  const now = Date.now();
  const meta = { agentType: 'general-purpose', description: desc, toolUseId: `toolu_h_${id}`, ...(parent ? { parentAgentId: parent } : {}),
    spawnDepth: parent ? 2 : 1, model: 'opus', ...(finished ? { finished: true } : {}) };
  const mp = join(fx.sub, `agent-${id}.meta.json`), tp = join(fx.sub, `agent-${id}.jsonl`);
  writeFileSync(mp, JSON.stringify(meta));
  writeFileSync(tp, JSON.stringify({ agentId: id, type: 'user' }) + '\n');
  const tT = (now - ago * MIN) / 1000;
  const mT = finished ? tT : tT - 60;
  utimesSync(tp, tT, tT);
  utimesSync(mp, mT, mT);
}
function land(fx, unit, exit = 0, extra = {}) {
  appendFileSync(join(fx.r, '.harness', 'landings.jsonl'), JSON.stringify({ t: Date.now(), unit, branch: `u/${unit}`, kind: 'land', exit, undone: false, ...extra }) + '\n');
}
function base(fx, extra = {}) {
  return { session_id: SID, transcript_path: join(fx.proj, `${SID}.jsonl`), cwd: fx.r, permission_mode: 'default', hook_event_name: 'PreToolUse', ...extra };
}
function start(fx, description, prompt = 'x', model = 'opus', extra = {}) {
  return base(fx, { tool_name: 'Agent', tool_use_id: `toolu_t${++fx.seq}`,
    tool_input: { description, prompt, subagent_type: 'general-purpose', model, run_in_background: true }, ...extra });
}
function run(fx, input) {
  const p = spawnSync(process.execPath, [fx.hook], { input: JSON.stringify(input), encoding: 'utf8', timeout: 30000 });
  const d = fwd(fx.dir).toLowerCase();
  cur.push([p.status, String(p.stderr || '').split(d).join('{fx}')]);
  return input;
}
const relayPrompt = (fx, o = {}) => [
  `Deliverable: ${o.copy ?? fwd(join(fx.units, 'relay'))}/ (unit relay)`,
  o.skills ?? 'Skills: R, M (rust-best-practices; the Microsoft rust-guidelines excerpt)',
  o.limit ?? 'token limit 6.8 M (expected 5.2 M, basis hc1-0110). Call budget 80.',
].join('\n');
function ready(fx) { land(fx, 'base'); writeFileSync(join(fx.b, 'rust-handback', 'probe.md'), 'ready'); }

begin('scope_named_session');
{ const fx = fixture();
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus'));
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus', { session_id: OTHER }));
  const fy = fixture({ plan: false });
  run(fy, start(fy, 'build-invariant: Rust relay', relayPrompt(fy), 'opus'));
  const fz = fixture({ session: '12345678' });
  run(fz, start(fz, 'build-invariant: Rust relay', relayPrompt(fz), 'opus')); }

begin('scope_internal_error');
{ const fx = fixture();
  rmSync(join(fx.b, 'RUST-TOP-STATE.md'));
  mkdirSync(join(fx.b, 'RUST-TOP-STATE.md'));
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus'));
  out.facts.scope_internal_error = /"ev":"error"/.test(readFileSync(fx.log, 'utf8')); }

begin('u1_kind_model');
{ const fx = fixture(); ready(fx);
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus'));
  const fy = fixture(); ready(fy);
  run(fy, start(fy, 'build: Rust relay', relayPrompt(fy), 'opus'));
  run(fy, start(fy, 'build-invariant: Rust relay', relayPrompt(fy), 'claude-sonnet-4-6')); }

begin('u1_needs');
{ const fx = fixture();
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus'));
  land(fx, 'base', 1, { undone: true });
  writeFileSync(join(fx.b, 'rust-handback', 'base.md'), 'a phase B unit must land, a hand-back is not enough');
  writeFileSync(join(fx.b, 'rust-handback', 'probe.md'), 'ready');
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus'));
  land(fx, 'base', 0);
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus'));
  const fy = fixture(); ready(fy);
  land(fy, 'base', 4, { kind: 'recheck', undone: true });
  run(fy, start(fy, 'build-invariant: Rust relay', relayPrompt(fy), 'opus')); }

begin('u1_second_helper');
{ const fx = fixture(); ready(fx);
  helper(fx, 'a111', { desc: 'build-invariant: Rust relay' });
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus'));
  const fy = fixture(); ready(fy);
  helper(fy, 'a111', { desc: 'build-invariant: Rust relay', finished: true });
  run(fy, start(fy, 'build-invariant: Rust relay', relayPrompt(fy), 'opus'));
  run(fy, start(fy, 'build-invariant: Rust relay', relayPrompt(fy), 'opus')); }

begin('u1_refused_admission');
{ const fx = fixture(); ready(fx);
  const first = run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus'));
  appendFileSync(join(fx.proj, `${SID}.jsonl`), JSON.stringify({ type: 'user', timestamp: new Date().toISOString(),
    message: { content: [{ type: 'tool_result', tool_use_id: first.tool_use_id, is_error: true, content: 'refused' }] } }) + '\n');
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus')); }

begin('u1_prompt');
{ const fx = fixture(); ready(fx);
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx, { copy: 'C:/Users/User/Documents/projects/harness-engineering' }), 'opus'));
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx, { copy: fwd(join(fx.units, 'relay2')) }), 'opus'));
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx, { skills: 'Read rust-best-practices SKILL.md.' }), 'opus'));
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx, { skills: 'Skills: R, M; also tauri-knowledge-patch' }), 'opus'));
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx, { limit: 'token limit 6.5 M' }), 'opus'));
  run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx, {
    copy: fwd(join(fx.units, 'relay')).replace(/^([A-Za-z]):/, (_, d) => '/' + d.toLowerCase()),
    skills: 'Read docs/.../vendor/rust-best-practices/SKILL.md and vendor/ms-rust-guidelines/excerpt (rust-guidelines).' }), 'opus')); }

begin('u1_phase_a');
{ const fx = fixture();
  run(fx, start(fx, 'build-invariant: Rust A-gate', 'Deliverable: .claude/hooks/unit-gate.mjs', 'opus'));
  run(fx, start(fx, 'build: Rust A-lanes', 'Deliverable: x', 'sonnet'));
  const fy = fixture(); land(fy, 'base');
  run(fy, start(fy, 'build: Rust pic', `Deliverable: ${fwd(join(fy.units, 'pic'))}\nSkills: R, N\ntoken limit 3.9 M`, 'sonnet'));
  writeFileSync(join(fy.b, 'rust-handback', 'A-lanes.md'), 'done');
  run(fy, start(fy, 'build: Rust pic', `Deliverable: ${fwd(join(fy.units, 'pic'))}\nSkills: R, N\ntoken limit 3.9 M`, 'sonnet')); }

begin('u1_no_row');
{ const fx = fixture();
  run(fx, start(fx, 'build: Rust ghost', 'x', 'sonnet'));
  run(fx, start(fx, 'refute: Rust level 1', 'read docs/program/monitor/round9/rust/crates', 'opus')); }

begin('u2');
{ const fx = fixture();
  run(fx, start(fx, 'build: fix the relay', 'Edit docs/program/monitor/round9/rust/crates/relay/src/lib.rs', 'sonnet'));
  run(fx, start(fx, 'fix it', `work in ${join(fx.units, 'relay')}\\src`, 'sonnet'));
  run(fx, start(fx, 'build: x', 'see C:\\x\\docs\\program\\monitor\\round9\\rust\\Cargo.toml', 'sonnet'));
  run(fx, start(fx, 'read: the relay', 'Read docs/program/monitor/round9/rust/crates/relay/src/lib.rs', 'sonnet'));
  run(fx, start(fx, 'build: the lander', 'Deliverable: research-tree/build/tools/lander.mjs (reads docs/program/monitor/round9/rust-notes)', 'sonnet')); }

function write(fx, agent, path, tool = 'Write') {
  return base(fx, { transcript_path: join(fx.sub, `agent-${agent}.jsonl`), agent_id: agent, agent_type: 'general-purpose',
    tool_name: tool, tool_use_id: `toolu_w${++fx.seq}`, tool_input: tool === 'Write' ? { file_path: path, content: 'x' } : { file_path: path, old_string: 'a', new_string: 'b' } });
}
begin('u3_copy');
{ const fx = fixture();
  helper(fx, 'b222', { desc: 'build-invariant: Rust relay' });
  helper(fx, 'c333', { desc: 'read: a part of relay', parent: 'b222' });
  run(fx, write(fx, 'b222', join(fx.units, 'relay', 'src', 'lib.rs')));
  run(fx, write(fx, 'b222', join(fx.dir, 'rust-work', 'target-relay', 'x.txt')));
  run(fx, write(fx, 'b222', join(fx.units, '_ready', 'relay')));
  run(fx, write(fx, 'b222', join(fx.b, 'rust-handback', 'relay.md')));
  run(fx, write(fx, 'b222', join(fx.r, 'docs', 'program', 'monitor', 'round9', 'rust', 'src', 'lib.rs'), 'Edit'));
  run(fx, write(fx, 'b222', join(fx.units, 'relay2', 'a.rs')));
  run(fx, write(fx, 'b222', join(fx.b, 'rust-handback', 'pic.md')));
  run(fx, write(fx, 'c333', join(fx.r, 'notes.md')));
  helper(fx, 'd444', { desc: 'build-invariant: Rust A-gate' });
  run(fx, write(fx, 'd444', join(fx.r, '.claude', 'hooks', 'unit-gate.mjs')));
  helper(fx, 'e555', { desc: 'read: something' });
  run(fx, write(fx, 'e555', join(fx.r, 'notes.md'))); }

begin('u3_start_lines');
{ const fx = fixture();
  run(fx, base(fx, { hook_event_name: 'PostToolUse', tool_name: 'Agent', tool_use_id: 'toolu_s1',
    tool_input: { description: 'build-invariant: Rust relay', prompt: 'x' }, tool_response: { status: 'async_launched', agentId: 'f666' } }));
  run(fx, write(fx, 'f666', join(fx.r, 'x.md')));
  run(fx, write(fx, 'f666', join(fx.units, 'relay', 'x.md'))); }

function gitRepo(fx, name, branch) {
  const g = join(fx.dir, name);
  mkdirSync(g);
  const git = (...a) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', '-c', 'core.hooksPath=/dev/null', ...a], { cwd: g, stdio: 'ignore' });
  git('init', '-q', '-b', 'main'); writeFileSync(join(g, 'a'), 'a'); git('add', 'a'); git('commit', '-q', '-m', 'a');
  if (branch !== 'main') git('checkout', '-q', '-b', branch);
  return g;
}
const sh = (fx, command, cwd, tool = 'Bash') => base(fx, { cwd: cwd || fx.r, tool_name: tool, tool_use_id: `toolu_b${++fx.seq}`, tool_input: { command } });
begin('u4');
{ const fx = fixture();
  const L = gitRepo(fx, 'landing', 'build'), U = gitRepo(fx, 'unit', 'u/relay');
  run(fx, sh(fx, 'git commit -m x', L));
  run(fx, sh(fx, `cd "${fwd(L)}" && git merge u/relay`));
  run(fx, sh(fx, `git -C ${fwd(L)} reset --hard HEAD~1`));
  run(fx, sh(fx, `Set-Location ${L}; git rebase main`, fx.r, 'PowerShell'));
  run(fx, sh(fx, 'git checkout build && git commit -m x', U));
  run(fx, sh(fx, 'git branch -f build HEAD', U));
  run(fx, sh(fx, 'git update-ref refs/heads/build HEAD', U));
  run(fx, sh(fx, 'git push . HEAD:build', U));
  run(fx, sh(fx, 'git checkout -B build', U));
  run(fx, sh(fx, 'git commit -m x', U));
  run(fx, sh(fx, `cd ${fwd(L)} && git merge --abort`));
  run(fx, sh(fx, `kit-unit land relay crates/relay/tests/a.rs`, L));
  run(fx, sh(fx, 'git log --oneline -3 && git status', L));
  run(fx, sh(fx, 'git branch --list build', U));
  run(fx, sh(fx, 'git checkout -b u/pic && git commit -m y', L));
  run(fx, { ...sh(fx, 'git commit -m x', L), session_id: OTHER }); }

begin('u6');
{ const fx = fixture();
  helper(fx, 'g777', { desc: 'build: Rust pic', finished: true });
  helper(fx, 'h888', { desc: 'build: Rust relay' });
  const send = (to) => base(fx, { tool_name: 'SendMessage', tool_use_id: `toolu_m${++fx.seq}`, tool_input: { to, message: 'fix it' } });
  run(fx, send('g777'));
  run(fx, start(fx, 'build: Rust pic', 'x', 'sonnet', { tool_input: { description: 'build: Rust pic', prompt: 'x', resume: 'g777', model: 'sonnet' } }));
  run(fx, send('h888'));
  run(fx, send('main')); }

begin('post_logs_start');
{ const fx = fixture();
  run(fx, base(fx, { hook_event_name: 'PostToolUse', tool_name: 'Agent', tool_use_id: 'toolu_s2',
    tool_input: { description: 'build: Rust pic', prompt: 'x' }, tool_response: { agentId: 'i999' } }));
  const l = readFileSync(fx.log, 'utf8').trim().split('\n').map((x) => JSON.parse(x)).find((o) => o.ev === 'start');
  out.facts.post_logs_start = { ...l, t: 0 }; }

for (const d of made) rmSync(d, { recursive: true, force: true });
process.stdout.write(JSON.stringify(out, null, 1) + '\n');

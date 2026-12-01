// The expected values of floor_gate/tests.rs, from the JavaScript hook (never from the Rust).
// Run: node <this file> [<folder holding floor-gate.mjs and count-gate.mjs>] > <this folder>/oracle.json
// (default folder: the clone's .claude/hooks). It walks the 22 cases of .claude/hooks/floor-gate.test.mjs, in the same
// order and with the same fixtures, runs the hook on each stop, and records per run the exit code, standard output and
// the log lines the run appended (without "t"; an "error" line without its "why", which names Node's own message).
// The fixtures are written into oracle.json as steps, so tests.rs builds the very same inputs.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, copyFileSync, writeFileSync, readFileSync, rmSync, existsSync, utimesSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const HOOKS = resolve(process.argv[2] || join(here, '..', '..', '..', '..', '..', '..', '..', '..', '..', '..', '.claude', 'hooks'));
const SID = 'd6598278-aaaa-bbbb-cccc-000000000001';
const OTHER = '11112222-aaaa-bbbb-cccc-000000000002';
const STATE = '# state\n\nSession d6598278, kind orchestrate\nCap 205 M tokens\n';
const WIDTHS = '# Widths\n\n## Declarations in force\n\n- width "build-invariant: Rust L1*" 2: RUST-RUN.md section 3, level 1 has 2 units\n';
const made = [];
const out = { cases: {} };
let steps = null;
let f = null;
let n = 0;

function row(unit, needs = [], lane = 'Rust L1', extra = {}) {
  return { unit, phase: 'B', level: 1, kind: 'build-invariant', model: 'opus', needs, expected_M: 1, limit_M: 1.3, basis: 'hc1-0110', calls: 40, lane, ...extra };
}
function fixture({ rows = [row('relay')], state = STATE, widths = WIDTHS, landings = [], handbacks = [], unitLog = [], plan = true, countGate = true } = {}) {
  const spec = { rows, state, widths, landings, handbacks, unitLog, plan, countGate };
  steps.push({ fixture: spec });
  const dir = mkdtempSync(join(tmpdir(), 'floor-oracle-'));
  made.push(dir);
  const repo = join(dir, 'repo');
  const hooks = join(repo, '.claude', 'hooks');
  mkdirSync(hooks, { recursive: true });
  copyFileSync(join(HOOKS, 'floor-gate.mjs'), join(hooks, 'floor-gate.mjs'));
  if (countGate) copyFileSync(join(HOOKS, 'count-gate.mjs'), join(hooks, 'count-gate.mjs'));
  const b = join(repo, 'research-tree', 'build');
  mkdirSync(join(b, 'rust-handback'), { recursive: true });
  if (plan) {
    mkdirSync(join(b, 'rust-plan'), { recursive: true });
    for (const r of rows) writeFileSync(join(b, 'rust-plan', `${r.unit}.json`), JSON.stringify(r, null, 1));
  }
  writeFileSync(join(b, 'RUST-TOP-STATE.md'), state);
  writeFileSync(join(b, 'WIDTHS.md'), widths);
  for (const h of handbacks) writeFileSync(join(b, 'rust-handback', `${h}.md`), 'done\n');
  mkdirSync(join(repo, '.harness'), { recursive: true });
  writeFileSync(join(repo, '.harness', 'landings.jsonl'), landings.map((l) => JSON.stringify(l) + '\n').join(''));
  if (unitLog.length) {
    mkdirSync(join(repo, '.claude', 'logs'), { recursive: true });
    writeFileSync(join(repo, '.claude', 'logs', 'unit-gate.jsonl'), unitLog.map((l) => JSON.stringify(l) + '\n').join(''));
  }
  const home = join(dir, 'home');
  const proj = join(home, '.claude', 'projects', repo.replace(/[^A-Za-z0-9]/g, '-'));
  mkdirSync(proj, { recursive: true });
  f = { dir, repo, home, proj };
  return f;
}
function helper(desc, { finished = false, sid = SID } = {}) {
  steps.push({ helper: { desc, finished, sid } });
  const d = join(f.proj, sid, 'subagents');
  mkdirSync(d, { recursive: true });
  const id = `a${(++n).toString(16).padStart(16, '0')}`;
  writeFileSync(join(d, `agent-${id}.jsonl`), '{"type":"user"}\n');
  writeFileSync(join(d, `agent-${id}.meta.json`), JSON.stringify({ description: desc, toolUseId: `toolu_${id}`, spawnDepth: 1, ...(finished ? { finished: true } : {}) }));
  if (finished) { const t = new Date(Date.now() - 60000); utimesSync(join(d, `agent-${id}.jsonl`), t, t); }
}
const logPath = () => join(f.repo, '.claude', 'logs', 'floor-gate', 'log.jsonl');
const logLines = () => (existsSync(logPath()) ? readFileSync(logPath(), 'utf8').trim().split('\n').map((l) => JSON.parse(l)) : []);
function record(step, r, before) {
  const log = logLines().slice(before).map(({ t, ...o }) => { if (o.ev === 'error') delete o.why; return o; });
  step.expect = { code: r.status, out: r.stdout, log };
  steps.push(step);
}
function stop({ sid = SID, active = false } = {}) {
  const env = { ...process.env, USERPROFILE: f.home, HOME: f.home };
  delete env.CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS;
  const input = { session_id: sid, transcript_path: join(f.proj, `${sid}.jsonl`), cwd: f.repo, hook_event_name: 'Stop', stop_hook_active: active };
  const before = logLines().length;
  const r = spawnSync(process.execPath, [join(f.repo, '.claude', 'hooks', 'floor-gate.mjs')], { input: JSON.stringify(input), encoding: 'utf8', env, timeout: 30000 });
  record({ stop: { sid, active } }, r, before);
}
function raw(text) {
  const before = logLines().length;
  const r = spawnSync(process.execPath, [join(f.repo, '.claude', 'hooks', 'floor-gate.mjs')], { input: text, encoding: 'utf8' });
  record({ raw: text }, r, before);
}
function test(name, body) { steps = out.cases[name] = []; body(); }

test('t01_scope_top_blocked', () => { fixture(); stop(); });
test('t02_scope_other_session', () => { fixture(); stop({ sid: OTHER }); });
test('t03_scope_no_plan', () => { fixture({ plan: false }); stop(); });
test('t04_scope_no_session_line', () => { fixture({ state: '# state\n' }); stop(); });
test('t05_needs_landed', () => {
  const rows = [row('relay', ['base'])];
  fixture({ rows }); stop();
  fixture({ rows, landings: [{ t: 1, unit: 'base', kind: 'land', exit: 0, undone: false }] }); stop();
});
test('t06_needs_undone', () => {
  fixture({ rows: [row('relay', ['base'])], landings: [{ t: 1, unit: 'base', kind: 'land', exit: 0, undone: false }, { t: 2, unit: 'base', kind: 'recheck', exit: 4, undone: true }] }); stop();
});
test('t07_needs_failed_and_exit_6', () => {
  const rows = [row('relay', ['base'])];
  fixture({ rows, landings: [{ t: 1, unit: 'base', kind: 'land', exit: 1, undone: true }] }); stop();
  fixture({ rows, landings: [{ t: 1, unit: 'base', kind: 'land', exit: 6 }] }); stop();
});
test('t08_needs_handed_back', () => {
  const rows = [row('l1-gate', ['A-lanes', 'A-scope'])];
  fixture({ rows, handbacks: ['A-lanes', 'A-scope'] }); stop();
  fixture({ rows, handbacks: ['A-lanes'] }); stop();
});
test('t09_started_unit_log', () => {
  fixture({ unitLog: [{ t: 1, sess: SID, ev: 'allow', unit: 'relay' }] }); stop();
  fixture({ unitLog: [{ t: 1, sess: SID, ev: 'deny', unit: 'relay' }] }); stop();
});
test('t10_started_other_session', () => { fixture({ unitLog: [{ t: 1, sess: OTHER, ev: 'allow', unit: 'relay' }] }); stop(); });
test('t11_started_helper', () => {
  fixture(); helper('build-invariant: Rust relay', { finished: true }); stop();
  fixture(); helper('build-invariant: Rust relay-2', { finished: true }); stop();
});
test('t12_done', () => {
  fixture({ landings: [{ t: 1, unit: 'relay', kind: 'land', exit: 0, undone: false }] }); stop();
  fixture({ handbacks: ['relay'] }); stop();
});
test('t13_hold_number', () => {
  fixture({ state: STATE + '- Hold relay: meter at 61 %, line 70 %\n' }); stop();
  fixture({ state: STATE + 'Hold relay: waiting\n' }); stop();
});
test('t14_hold_all_and_other', () => {
  fixture({ state: STATE + 'Hold all: QUIET held by A-time, 10 min\n' }); stop();
  fixture({ state: STATE + 'Hold l1-gate: needs his click, 1 relay\n' }); stop();
});
test('t15_slot_limit', () => {
  fixture({ rows: [row('relay', [], 'Rust L2')] });
  for (let k = 0; k < 19; k++) helper(`read: other ${k}`);
  stop(); helper('read: other 19'); stop();
});
test('t16_lane_at_width', () => {
  fixture({ rows: [row('relay'), row('l1-gate'), row('layout', [], 'Rust L2')] });
  helper('build-invariant: Rust L1 one'); helper('build-invariant: Rust L1 two'); stop();
});
test('t17_lane_by_row', () => {
  fixture({ rows: [row('relay'), row('l1-gate', [], 'Rust L1', { kind: 'run' })] });
  helper('run: Rust l1-gate'); stop(); helper('build-invariant: Rust L1 extra'); stop();
});
test('t18_bad_widths', () => { fixture({ widths: WIDTHS + 'width "x" two: no number here\n' }); stop(); });
test('t19_eight_blocks', () => {
  fixture();
  for (let k = 1; k <= 8; k++) stop({ active: k > 1 });
  stop({ active: true }); stop({ active: false });
});
test('t20_new_chain', () => { fixture(); stop(); stop({ active: true }); stop({ active: false }); });
test('t21_count_gate_missing', () => { fixture({ countGate: false }); stop(); });
test('t22_unreadable_and_other_events', () => {
  fixture(); raw('not json'); raw(JSON.stringify({ session_id: SID, hook_event_name: 'PreToolUse' }));
});

for (const d of made) rmSync(d, { recursive: true, force: true });
process.stdout.write(JSON.stringify(out, null, 1) + '\n');

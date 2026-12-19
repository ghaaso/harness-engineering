// Unit gate (version 1, 2026-11-30, piece A-gate of the Rust move; owner: r58-0038). Rules U1, U2, U3, U4 and U6 of
// research-tree/build/RUST-RUN.md section 4: what holds the run's builders to the plan's units and copies. (U5, the
// floor, is floor-gate.mjs.)
//
// Acts only while research-tree/build/rust-plan/ exists, and only on the session that research-tree/build/RUST-TOP-STATE.md
// names on its "Session <first 8 characters>" line and on that session's helpers (their hook input carries the same
// session_id). Any other session passes untouched. An internal error lets the call through and is logged.
// The first-page build (2026-12-01, helper W1):
// owner: fp1-0013
// The sessions named on the "Session <first 8 characters>" lines of research-tree/build/FIRST-PAGE-BUILD-STATE.md are
// held too, with their helpers, against the fp- rows only. For them a row whose unit does not start with "fp-" counts as
// no row, so an old Rust row is never theirs to start. The one-helper-a-unit rule counts the helpers of all those
// sessions. A session that RUST-TOP-STATE.md names is held exactly as before.
//
// A builder: an Agent or Task start whose description is "<kind>: Rust <unit>" and for which a row
// research-tree/build/rust-plan/<unit>.json exists (the row format of research-tree/build/briefs/RUST-PHASE-A.md,
// Common). Rows of phase "B" are the units; rows of phase "A" are the preparation's pieces, which by their brief write in
// the main checkout, so the copy rules (U1's prompt checks, U3) hold phase B rows only.
//
// Refused, with one plain line (exit 2):
//  U1 (PreToolUse Agent, Task) a builder whose kind or model differs from its row; a unit its row needs that has not
//     landed (a line of <project>/.harness/landings.jsonl, written by kit-unit land, with exit 0 or 6 and not undone
//     since; a need whose row is not phase B, or that has no row, such as the probe, counts also when its hand-back
//     research-tree/build/rust-handback/<need>.md exists); a second helper for the unit while one runs (counted from the
//     app's helper files as count-gate.mjs counts, plus starts this gate admitted in the last 16.7 s that have not shown);
//     for a phase B row, a prompt with no "Deliverable:" line naming the unit's copy (<copies_dir>/<unit>, copies_dir
//     from .harness/kit.json, default C:/rust-work/units), one that does not name each of its row's skill files or names
//     another (by file name as the migration gate knows them, or on a line "Skills: R, M"), or one with no line holding
//     the word limit and the row's limit_M in M. A "<kind>: Rust <unit>" start of a building kind with no row at all
//     is refused too (a builder is a planned unit).
//  U2 (PreToolUse Agent, Task) a start that is not a builder, of a kind that may write (any kind but locate, extract,
//     read, collect, run, analyse, refute; a description with no kind counts as writing), whose prompt names the Rust
//     workspace (docs/program/monitor/round9/rust) or a unit's copy.
//  U3 (PreToolUse Write, Edit, MultiEdit, NotebookEdit) by a phase B builder or a helper below it: a path outside its
//     copy, its build folder (<the copies folder's parent>/target-<unit>), its ready file (<copies_dir>/_ready/<unit>,
//     RUST-RUN.md section 3) and its hand-back file (research-tree/build/rust-handback/<unit>.md). Helper to unit: the helper's meta description (its parents
//     followed), else this gate's own "start" lines.
//  U4 (PreToolUse Bash, PowerShell) a git commit, merge, reset, rebase, cherry-pick, revert, pull or am in a checkout
//     whose branch is the landing branch (kit.json landing_branch, default build; read at the folder the command runs
//     in, cd and git -C followed, a checkout or switch earlier in the same command counted); and anything that moves the
//     landing branch by name (checkout -B, switch -C, branch -f/-m/-M/-c/-C/-d/-D or create, update-ref, a push or
//     fetch refspec into it). The landing line moves only through kit-unit land, whose own git calls are not shell
//     calls of a session. --abort and --quit pass.
//  U6 (PreToolUse SendMessage, and an Agent call with "resume") to a helper of this session that has finished (its
//     meta says finished and its transcript was not written after it): a repair is a fresh helper.
// PostToolUse on Agent and Task logs the start's agent id with its unit (the map U3 falls back on); never blocks.
//
// Cannot see: a wrong row; a prompt that hides a path; writes through the shell (they never land; the run report
// lists changes in the main checkout); a script that hides its git call (the report compares commits on the landing
// branch with landings.jsonl).
// Log: .claude/logs/unit-gate.jsonl (git ignores .claude/logs).
import { readFileSync, existsSync, appendFileSync, mkdirSync, statSync, renameSync, rmSync, rmdirSync, readdirSync,
  openSync, readSync, fstatSync, closeSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, resolve, join, basename } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..', '..');
const PLAN_DIR = resolve(root, 'research-tree', 'build', 'rust-plan');
const TOP_STATE = resolve(root, 'research-tree', 'build', 'RUST-TOP-STATE.md');
const FP_STATE = resolve(root, 'research-tree', 'build', 'FIRST-PAGE-BUILD-STATE.md');
const FP_PREFIX = 'fp-';
const HANDBACK = resolve(root, 'research-tree', 'build', 'rust-handback');
const KIT_JSON = resolve(root, '.harness', 'kit.json');
const LANDINGS = resolve(root, '.harness', 'landings.jsonl');
const LOGDIR = resolve(root, '.claude', 'logs');
const LOG = resolve(LOGDIR, 'unit-gate.jsonl');
const LOCK = resolve(LOGDIR, 'unit-gate.lock');
const RUST_WS = 'docs/program/monitor/round9/rust';
const DEFAULT_COPIES = 'C:/rust-work/units'; // RUST-PHASE-A.md, Common: "The unit's builder works in C:/rust-work/units/<unit>/"

// The count gate's measured constants (count-gate.mjs, t8-0100 to t8-0102): a running helper writes at least every
// 10.8 min; a finished helper's transcript is written at most 0.1 s after its meta; an admitted start shows its meta
// within 16.7 s.
const T_QUIET_MS = 10.8 * 60000;
const REVIVED_MS = 100;
const PENDING_MS = 16.7 * 1000;
const LOCK_STALE_MS = 2000; // one decision holds the lock for a few file reads
const LOCK_WAIT_MS = 4000;
// Kinds that do not write (tier-routes.json): a start of these may name the Rust folders without being a unit.
const READ_KINDS = new Set(['locate', 'extract', 'read', 'collect', 'run', 'analyse', 'refute']);
const UNIT_RE = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/; // a unit name is a file name in rust-plan/
const BUILD_KINDS = new Set(['build', 'build-invariant']);
// Skill files as the migration gate names them (migration-gate.mjs, SKILL).
const SKILL = { R: /rust-best-practices/i, M: /rust-guidelines|pragmatic rust/i, P: /tauri-knowledge-patch/i, C: /tauri-commands(?!-)/i,
  S: /tauri-security-capabilities-authoring/i, W: /tauri-bundling-windows-signing/i, N: /wasm-note/i };

const short = (e) => String((e && e.message) || e).replace(/\s+/g, ' ').slice(0, 160);
const normAgent = (a) => String(a).trim().replace(/^agent-/, '');
const low = (s) => String(s ?? '').replace(/\\/g, '/').toLowerCase();
const sleep = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
function append(o) { mkdirSync(LOGDIR, { recursive: true }); appendFileSync(LOG, JSON.stringify({ t: Date.now(), ...o }) + '\n'); }
function log(o) { try { append(o); } catch {} }

// ---- the hook -------------------------------------------------------------------------------------------------------
let j;
try { j = JSON.parse(readFileSync(0, 'utf8')); } catch { process.exit(0); }
if (!j || typeof j !== 'object' || !existsSync(PLAN_DIR)) process.exit(0);
const ev = String(j.hook_event_name || '');
const tool = String(j.tool_name || '');
const ti = j.tool_input && typeof j.tool_input === 'object' ? j.tool_input : {};
const sess = typeof j.session_id === 'string' ? j.session_id : '';
const by = j.agent_id ? normAgent(j.agent_id) : null;
const tu = typeof j.tool_use_id === 'string' ? j.tool_use_id : null;
const isAgent = tool === 'Agent' || tool === 'Task';
var rec = { sess: sess.slice(0, 8), by, tu, tool };

let top = null, fps = [];
try { top = topSession(); } catch (e) { log({ ev: 'error', ...rec, why: 'RUST-TOP-STATE.md: ' + short(e) }); }
const isTop = !!top && sess.startsWith(top);
if (!isTop) { try { fps = sessionsOf(FP_STATE); } catch (e) { log({ ev: 'error', ...rec, why: 'FIRST-PAGE-BUILD-STATE.md: ' + short(e) }); } }
const FP = !isTop && fps.some((s) => sess.startsWith(s));
if (!isTop && !FP) process.exit(0);

let why = null;
try {
  if (ev === 'PostToolUse' && isAgent) logStart();
  else if (ev === 'PreToolUse') {
    if (isAgent) why = ti.resume ? reviveGate(String(ti.resume)) || startGate() : startGate();
    else if (tool === 'SendMessage') why = reviveGate(typeof ti.to === 'string' ? ti.to : '');
    else if (['Write', 'Edit', 'MultiEdit', 'NotebookEdit'].includes(tool)) why = writeGate();
    else if (tool === 'Bash' || tool === 'PowerShell') why = shellGate();
  }
} catch (e) { log({ ev: 'error', ...rec, why: 'internal: ' + short(e) }); process.exit(0); }
if (why) { log({ ev: 'deny', ...rec, why }); process.stderr.write(why + '\n'); process.exit(2); }
process.exit(0);

// ---- the run's files ------------------------------------------------------------------------------------------------
function topSession() {
  if (!existsSync(TOP_STATE)) return null;
  const m = /^Session\s+([0-9a-f]{8})\b/im.exec(readFileSync(TOP_STATE, 'utf8').replace(/^\uFEFF/, ''));
  return m ? m[1].toLowerCase() : null;
}

// Every "Session <first 8 characters>" line of a state file, in order (the first-page build's coordinators).
function sessionsOf(p) {
  if (!existsSync(p)) return [];
  return [...readFileSync(p, 'utf8').replace(/^﻿/, '').matchAll(/^Session\s+([0-9a-f]{8})\b/gim)].map((m) => m[1].toLowerCase());
}

function kit() {
  let k = {};
  try { k = JSON.parse(readFileSync(KIT_JSON, 'utf8').replace(/^\uFEFF/, '')) || {}; } catch {}
  const raw = typeof k.copies_dir === 'string' && k.copies_dir.trim() ? k.copies_dir.trim().replace(/\{project\}/g, basename(root)) : DEFAULT_COPIES;
  const copies = absOf(raw, root);
  return { copies, landing: typeof k.landing_branch === 'string' && k.landing_branch.trim() ? k.landing_branch.trim() : 'build' };
}

// The row of a unit: null when there is no row file; throws when the file is there but cannot be read.
function rowOf(unit) {
  if (!UNIT_RE.test(unit)) return null;
  if (FP && !unit.toLowerCase().startsWith(FP_PREFIX)) return null; // the first-page build holds its fp- rows only
  const p = join(PLAN_DIR, unit + '.json');
  if (!existsSync(p)) return null;
  const read = () => JSON.parse(readFileSync(p, 'utf8').replace(/^\uFEFF/, ''));
  let r;
  try { r = read(); } catch { sleep(60); r = read(); } // one retry: a write in progress
  if (!r || typeof r !== 'object' || Array.isArray(r)) throw new Error(`rust-plan/${unit}.json is not an object`);
  return r;
}
function phaseB(r) { return String(r && r.phase).toUpperCase() === 'B'; }

// "<kind>: Rust <unit>" -> { kind, unit }
function builderOf(desc) {
  const m = /^\s*([a-z][a-z-]*)\s*:\s*rust\s+([A-Za-z0-9._-]+)/i.exec(String(desc || ''));
  return m ? { kind: m[1].toLowerCase(), unit: m[2].replace(/[.]+$/, '') } : null;
}

function family(m) {
  const s = typeof m === 'string' ? m.toLowerCase().trim() : '';
  return ['haiku', 'sonnet', 'opus', 'fable', 'mythos'].find((f) => s.includes(f)) || s || null;
}

// Units landed, from the lines kit-unit land writes: exit 0 (landed, or a re-check passed) or 6 (already in the
// landing branch); a re-check that failed and was undone (exit 4, undone) takes it back out.
function landed() {
  const out = new Set();
  let text = '';
  try { text = readFileSync(LANDINGS, 'utf8'); } catch (e) { if (e.code !== 'ENOENT') throw e; }
  for (const l of text.split('\n')) {
    if (!l.trim()) continue;
    let o; try { o = JSON.parse(l); } catch { continue; }
    if (!o || typeof o.unit !== 'string') continue;
    const x = Number(o.exit);
    if (x === 0 || x === 6) out.add(o.unit);
    else if (x === 4 && o.undone === true) out.delete(o.unit);
  }
  return out;
}

// ---- paths ----------------------------------------------------------------------------------------------------------
function absOf(p, cwd) {
  let s = String(p || '').trim().replace(/^\\\\\?\\|^\/\/\?\//, '');
  const g = /^\/([a-zA-Z])(\/.*|)$/.exec(s); if (g) s = g[1] + ':' + (g[2] || '/');
  return resolve(cwd || root, s);
}
function inside(abs, dir) { const a = low(abs), d = low(dir).replace(/\/+$/, ''); return a === d || a.startsWith(d + '/'); }
// Spellings of a folder a prompt may use: C:/x/y, C:\x\y, /c/x/y (compared lower-case, / between folders).
function spellings(abs) {
  const a = low(abs).replace(/\/+$/, '');
  const out = [a];
  const d = /^([a-z]):(\/.*)$/.exec(a); if (d) out.push('/' + d[1] + d[2]);
  return out;
}
// Does text name the folder (followed by an end, a / or a character that cannot be in a name)?
function names(text, abs) {
  const t = low(text);
  for (const s of spellings(abs)) {
    for (let k = t.indexOf(s); k >= 0; k = t.indexOf(s, k + 1)) {
      const c = t[k + s.length];
      if (c === undefined || !/[a-z0-9._-]/.test(c)) return true;
    }
  }
  return false;
}

// ---- the app's helper files (as count-gate.mjs reads them) -----------------------------------------------------------
function sessionDir(x) {
  const tp = typeof x.transcript_path === 'string' ? x.transcript_path.trim() : '';
  if (!tp || !/\.jsonl$/i.test(tp)) return null;
  if (/[\\/]subagents[\\/][^\\/]+\.jsonl$/i.test(tp)) return dirname(tp);
  return join(dirname(tp), basename(tp).replace(/\.jsonl$/i, ''), 'subagents');
}
function readMeta(d, id) {
  for (let k = 0; k < 2; k++) {
    try { return JSON.parse(readFileSync(join(d, `agent-${id}.meta.json`), 'utf8')); } catch { if (k === 0) sleep(20); }
  }
  return null;
}
function mtime(p) { try { return statSync(p).mtimeMs; } catch { return null; } }

// Running helpers of the session folder (count-gate.mjs's count, without its pending part).
function running(d, now) {
  let names = [];
  try { names = readdirSync(d); } catch (e) { if (e.code !== 'ENOENT') throw e; }
  const info = new Map();
  for (const n of names) {
    const m = /^agent-([A-Za-z0-9_-]{1,80})\.meta\.json$/.exec(n);
    if (!m) continue;
    const mm = mtime(join(d, n));
    if (mm == null) continue;
    info.set(m[1], { mm, tm: mtime(join(d, `agent-${m[1]}.jsonl`)) });
  }
  const metas = new Map();
  const metaOf = (id) => { if (!metas.has(id)) metas.set(id, readMeta(d, id)); return metas.get(id); };
  const last = (i) => Math.max(i.mm, i.tm ?? -Infinity);
  const tree = new Map();
  for (const [id, i] of info) {
    if (now - last(i) > T_QUIET_MS) continue;
    let cur = id, w = last(i);
    for (let g = 0; g < 12 && cur && info.has(cur); g++) {
      if (!(tree.get(cur) >= w)) tree.set(cur, w);
      const p = metaOf(cur) && metaOf(cur).parentAgentId;
      cur = p ? normAgent(p) : null;
    }
  }
  const out = [];
  for (const [id, w] of tree) {
    const i = info.get(id), m = metaOf(id);
    if (now - w > T_QUIET_MS) continue;
    const revived = i.tm != null && i.tm > i.mm + REVIVED_MS;
    if (m && m.finished === true && !revived) continue;
    out.push({ id, desc: String((m && m.description) || ''), tu: m ? m.toolUseId : null });
  }
  const tus = new Set();
  for (const n of names) {
    const m = /^agent-([A-Za-z0-9_-]{1,80})\.meta\.json$/.exec(n);
    if (!m) continue;
    const mt = info.has(m[1]) && now - last(info.get(m[1])) <= PENDING_MS + 60000 ? metaOf(m[1]) : null;
    if (mt && mt.toolUseId) tus.add(mt.toolUseId);
  }
  return { running: out, tus };
}

// This gate's log back to the first line older than tMin (count-gate.mjs's since()).
function since(path, tMin, when) {
  let fd;
  try { fd = openSync(path, 'r'); } catch (e) { if (e.code === 'ENOENT') return ''; throw e; }
  try {
    let pos = fstatSync(fd).size;
    const parts = [];
    while (pos > 0) {
      const n = Math.min(1 << 20, pos); pos -= n;
      const b = Buffer.alloc(n); readSync(fd, b, 0, n, pos);
      parts.unshift(b);
      const first = b.indexOf(10);
      if (first >= 0 && first + 1 < n) {
        const t = when(b.subarray(first + 1, Math.min(n, first + 4097)).toString('utf8'));
        if (t != null && t < tMin) break;
      }
    }
    let s = Buffer.concat(parts).toString('utf8');
    if (pos > 0) s = s.slice(s.indexOf('\n') + 1);
    return s;
  } finally { closeSync(fd); }
}
function logLines(text) {
  const out = [];
  for (const l of text.split('\n')) { if (!l.trim()) continue; try { const o = JSON.parse(l); if (o && typeof o === 'object') out.push(o); } catch {} }
  return out;
}
// Admissions whose result in the caller's transcript is an error: another hook or the app refused the start (count-gate.mjs, fix B2).
function refusedStarts(d, allows) {
  const out = new Set();
  const byFile = new Map();
  for (const a of allows) {
    const f = a.by ? join(d, `agent-${a.by}.jsonl`) : join(dirname(dirname(d)), basename(dirname(d)) + '.jsonl');
    if (!byFile.has(f)) byFile.set(f, []);
    byFile.get(f).push(a);
  }
  for (const [f, as] of byFile) {
    const tMin = Math.min(...as.map((a) => Number(a.t) || 0)) - 1000;
    const text = since(f, tMin, (s) => { const m = /"timestamp":"([^"]+)"/.exec(s); return m ? Date.parse(m[1]) : null; });
    for (const a of as) {
      const key = '"tool_use_id":"' + a.tu + '"';
      for (let k = text.indexOf(key); k >= 0; k = text.indexOf(key, k + 1)) {
        const ls = text.lastIndexOf('\n', k) + 1, le = text.indexOf('\n', k);
        const line = text.slice(ls, le < 0 ? text.length : le);
        if (/"type":"tool_result"/.test(line) && /"is_error":true/.test(line)) { out.add(a.tu); break; }
      }
    }
  }
  return out;
}

function agentOf(tr) {
  if (tr && typeof tr === 'object') {
    for (const k of ['agentId', 'agent_id']) if (typeof tr[k] === 'string' && tr[k]) return normAgent(tr[k]);
  }
  const m = /agent[_ ]?id["']?\s*[:=]\s*["']?([A-Za-z0-9_-]{6,})/i.exec(typeof tr === 'string' ? tr : JSON.stringify(tr ?? ''));
  return m ? normAgent(m[1]) : null;
}

// ---- PostToolUse: the map from a helper to its unit -----------------------------------------------------------------
function logStart() {
  const b = builderOf(ti.description);
  log({ ev: 'start', ...rec, agent: agentOf(j.tool_response), unit: b ? b.unit : null });
}

// ---- U1 and U2: a start -----------------------------------------------------------------------------------------------
function startGate() {
  const desc = String(ti.description ?? '').trim();
  const prompt = String(ti.prompt ?? '');
  const b = builderOf(desc);
  let row = null;
  if (b) {
    try { row = rowOf(b.unit); } catch (e) {
      return `unit gate (U1): the row of ${b.unit} cannot be read (${short(e)}); its builder waits until research-tree/build/rust-plan/${b.unit}.json is fixed.`;
    }
  }
  if (!row) {
    const kind = (/^\s*([a-z][a-z-]*)\s*:/i.exec(desc) || [])[1];
    const k = kind ? kind.toLowerCase() : null;
    if (b && BUILD_KINDS.has(k) && FP && !b.unit.toLowerCase().startsWith(FP_PREFIX)) {
      return `unit gate (U1): "${desc.slice(0, 60)}" names ${b.unit}, which is not a unit of the first-page build; its builders are the fp- rows of research-tree/build/rust-plan/ (FIRST-PAGE-ORCH.md section (c)).`;
    }
    if (b && BUILD_KINDS.has(k)) {
      return `unit gate (U1): "${desc.slice(0, 60)}" names Rust unit ${b.unit}, which has no row research-tree/build/rust-plan/${b.unit}.json; a builder is a planned unit (RUST-RUN.md section 4).`;
    }
    if (k && READ_KINDS.has(k)) return null;
    const { copies } = kit();
    const ws = resolve(root, RUST_WS);
    const hit = names(prompt, ws) || namesRelative(prompt) ? RUST_WS : names(prompt, copies) ? low(copies) : null;
    if (hit) {
      return `unit gate (U2): "${desc.slice(0, 60)}" is not a planned unit (no "<kind>: Rust <unit>" with a row in research-tree/build/rust-plan/) and its prompt names ${hit}; building in the Rust folders happens only inside a unit (RUST-RUN.md section 4).`;
    }
    return null;
  }

  const unit = b.unit;
  const what = `the builder of ${unit}`;
  const rk = String(row.kind || '').toLowerCase(), rm = family(row.model), m = family(ti.model);
  if (rk !== b.kind || rm !== m) {
    return `unit gate (U1): ${what} is started as ${b.kind} on ${m || 'no model'}; its row says ${rk || 'no kind'} on ${rm || 'no model'} (research-tree/build/rust-plan/${unit}.json).`;
  }
  const needs = Array.isArray(row.needs) ? row.needs.map(String) : [];
  if (needs.length) {
    const L = landed();
    const missing = [];
    for (const n of needs) {
      if (L.has(n)) continue;
      let nr = null; try { nr = rowOf(n); } catch {}
      if (!phaseB(nr) && UNIT_RE.test(n) && existsSync(join(HANDBACK, n + '.md'))) continue;
      missing.push(n);
    }
    if (missing.length) {
      return `unit gate (U1): ${what} waits: ${missing.join(', ')} ${missing.length > 1 ? 'have' : 'has'} not landed (.harness/landings.jsonl${missing.some((n) => { try { return !phaseB(rowOf(n)); } catch { return true; } }) ? ', or a hand-back in research-tree/build/rust-handback/ for a piece that does not land' : ''}).`;
    }
  }
  if (phaseB(row)) {
    const p = promptFaults(row, unit, prompt);
    if (p) return `unit gate (U1): ${what}: ${p}`;
  }

  // No second helper for the unit: running helpers, and starts admitted here that have not shown yet. Under a lock,
  // so two starts in one message cannot both pass.
  const d = sessionDir(j);
  if (!d) { log({ ev: 'error', ...rec, unit, why: 'no transcript_path: second-helper check skipped' }); return null; }
  if (!lock()) { log({ ev: 'error', ...rec, unit, why: 'lock not taken in time: second-helper check skipped' }); return null; }
  try {
    const now = Date.now();
    const { running: run, tus } = running(d, now);
    if (FP) for (const od of otherSessionDirs(d)) run.push(...running(od, now).running); // one helper a unit over the named sessions
    const twin = run.find((r) => { const x = builderOf(r.desc); return x && x.unit === unit; });
    if (twin) return `unit gate (U1): a helper for ${unit} runs already (${twin.id}, "${twin.desc.slice(0, 50)}"); one helper a unit, a repair starts after it has finished.`;
    const recent = logLines(since(LOG, now - PENDING_MS, (s) => { const mm = /^\{"t":(\d+)/.exec(s); return mm ? Number(mm[1]) : null; }))
      .filter((o) => o.ev === 'allow' && o.unit === unit && o.sess === rec.sess && now - (Number(o.t) || 0) <= PENDING_MS && o.tu && !tus.has(o.tu));
    const refused = recent.length ? refusedStarts(d, recent) : new Set();
    const pend = recent.find((o) => !refused.has(o.tu));
    if (pend) return `unit gate (U1): a helper for ${unit} was admitted ${((now - pend.t) / 1000).toFixed(0)} s ago (${pend.tu}) and has not shown yet; one helper a unit. Retry after its finish notice.`;
    append({ ev: 'allow', ...rec, unit });
  } finally { unlock(); }
  return null;
}

// The helper folders of the other sessions FIRST-PAGE-BUILD-STATE.md names (<project>/<session id>/subagents).
function otherSessionDirs(d) {
  const proj = dirname(dirname(d)), mine = basename(dirname(d)).toLowerCase(), out = [];
  let es = [];
  try { es = readdirSync(proj, { withFileTypes: true }); } catch { return out; }
  for (const e of es) {
    const n = e.name.toLowerCase();
    if (e.isDirectory() && n !== mine && fps.some((s) => n.startsWith(s))) out.push(join(proj, e.name, 'subagents'));
  }
  return out;
}

// Relative spellings of the Rust workspace in a prompt (docs/program/monitor/round9/rust, either slash).
function namesRelative(text) {
  const t = low(text), s = RUST_WS;
  for (let k = t.indexOf(s); k >= 0; k = t.indexOf(s, k + 1)) {
    const c = t[k + s.length];
    if (c === undefined || !/[a-z0-9._-]/.test(c)) return true;
  }
  return false;
}

// U1's checks of a phase B builder's prompt: its copy as Deliverable, its skill files and no other, its limit.
function promptFaults(row, unit, prompt) {
  const { copies } = kit();
  const copy = join(copies, unit);
  const dl = prompt.split(/\r?\n/).filter((l) => /deliverable\s*:/i.test(l));
  if (!dl.some((l) => names(l.slice(l.search(/deliverable\s*:/i)), copy))) {
    return `its prompt has no "Deliverable:" line naming its copy ${low(copy)}/ (RUST-RUN.md section 4, U1).`;
  }
  const want = new Set((Array.isArray(row.skills) ? row.skills : []).map((s) => String(s).toUpperCase()));
  const named = new Set();
  for (const [k, re] of Object.entries(SKILL)) if (re.test(prompt)) named.add(k);
  for (const l of prompt.split(/\r?\n/)) {
    const m = /^\W*skills?(?:\s+files?)?\s*:\s*(.*)$/i.exec(l);
    if (!m) continue;
    const list = m[1].replace(/\(.*?\)/g, ' ');
    if (/^\s*(?:none|-)?\s*\.?\s*$/i.test(list)) continue;
    for (const x of list.split(/[\s,;/]+|\band\b/)) if (/^[A-Z]$/.test(x.replace(/\.$/, ''))) named.add(x.replace(/\.$/, ''));
  }
  const missing = [...want].filter((k) => !named.has(k));
  const extra = [...named].filter((k) => !want.has(k));
  if (missing.length || extra.length) {
    return `its prompt must name its row's skill files ${want.size ? [...want].join(', ') : '(none)'} and no other${missing.length ? `; missing ${missing.join(', ')}` : ''}${extra.length ? `; not its own: ${extra.join(', ')}` : ''} (by file name, or a line "Skills: R, M").`;
  }
  const lim = Number(row.limit_M);
  if (!Number.isFinite(lim) || lim <= 0) return `its row has no limit_M (research-tree/build/rust-plan/${unit}.json).`;
  const ok = prompt.split(/\r?\n/).some((l) => /limit/i.test(l) && [...l.matchAll(/(\d+(?:\.\d+)?)\s*M\b/g)].some((x) => Math.abs(Number(x[1]) - lim) < 0.051));
  if (!ok) return `its prompt has no limit line with its row's limit ${lim} M (e.g. "token limit ${lim} M").`;
  return null;
}

// ---- U6: no revival ---------------------------------------------------------------------------------------------------
function reviveGate(to0) {
  const to = normAgent(String(to0 || '').replace(/\s*\[[^\]]*\]$/, ''));
  if (!to || !/^[A-Za-z0-9_-]{1,80}$/.test(to)) return null;
  const d = sessionDir(j);
  if (!d || !existsSync(join(d, `agent-${to}.meta.json`))) return null;
  const m = readMeta(d, to);
  if (!m || m.finished !== true) return null;
  const mm = mtime(join(d, `agent-${to}.meta.json`)), tm = mtime(join(d, `agent-${to}.jsonl`));
  if (tm != null && mm != null && tm > mm + REVIVED_MS) return null; // revived already and running: only a message
  return `unit gate (U6): helper ${to} ("${String(m.description || '').slice(0, 50)}") has finished; a finished helper is not revived, a repair is a fresh helper (RUST-RUN.md section 4).`;
}

// ---- U3: a unit's helper writes only in its copy ----------------------------------------------------------------------
function unitOfAgent(d, agent) {
  let cur = agent;
  for (let g = 0; g < 12 && cur; g++) {
    const m = d ? readMeta(d, cur) : null;
    if (!m) break;
    const b = builderOf(m.description);
    if (b) { const r = rowOf(b.unit); if (r) return phaseB(r) ? b.unit : null; }
    cur = m.parentAgentId ? normAgent(m.parentAgentId) : null;
  }
  // No meta to read: this gate's own start lines.
  let unit = null;
  for (const o of logLines(since(LOG, 0, () => null))) if (o.ev === 'start' && o.agent === agent && o.unit) unit = o.unit;
  if (unit) { const r = rowOf(unit); if (r && phaseB(r)) return unit; }
  return null;
}

function writeGate() {
  if (!by) return null;
  const unit = unitOfAgent(sessionDir(j), by);
  if (!unit) return null;
  const p = ti.file_path || ti.notebook_path || ti.path;
  if (typeof p !== 'string' || !p.trim()) return null;
  const abs = absOf(p, typeof j.cwd === 'string' && j.cwd ? j.cwd : root);
  const { copies } = kit();
  const copy = join(copies, unit), build = join(dirname(copies), 'target-' + unit), hb = join(HANDBACK, unit + '.md');
  const ready = join(copies, '_ready', unit); // RUST-RUN.md section 3: the file that hands the unit to the lander
  if (inside(abs, copy) || inside(abs, build) || low(abs) === low(hb) || low(abs) === low(ready)) return null;
  return `unit gate (U3): the helper of unit ${unit} writes only in its copy ${low(copy)}/, its build folder ${low(build)}/, its ready file ${low(ready)} and its hand-back ${low(hb)}; not ${low(abs)}.`;
}

// ---- U4: the landing line moves only through kit-unit land ------------------------------------------------------------
function gitTry(cwd, args) {
  try { return execFileSync('git', args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], timeout: 10000 }); } catch { return null; }
}
function shellGate() {
  const text = String(ti.command ?? '');
  if (!/\bgit\b/.test(text)) return null;
  const { landing } = kit();
  const L = landing.toLowerCase();
  const refL = 'refs/heads/' + L;
  let cwd = typeof j.cwd === 'string' && j.cwd ? j.cwd : root;
  const assumed = new Map(); // checkout top -> the branch a checkout or switch earlier in this command moved it to
  const topAt = (gopts, c) => { const g = /-C\s+["']?([^"'\s]+)/.exec(gopts); return (gitTry(g ? absOf(g[1], c) : c, ['rev-parse', '--show-toplevel']) || '').trim(); };
  const branchAt = (t) => assumed.has(low(t)) ? assumed.get(low(t)) : (gitTry(t, ['symbolic-ref', '--short', '-q', 'HEAD']) || '').trim().toLowerCase();
  const refuse = (what) => `unit gate (U4): ${what}; the landing branch ${landing} moves only through kit-unit land (RUST-RUN.md section 4).`;
  for (const seg0 of text.replace(/\\/g, '/').split(/\r?\n|;|&&|\|\||\|/)) {
    const seg = seg0.trim();
    const cd = /^(?:cd|pushd|set-location|sl)\s+(?:-\w+\s+)?["']?([^"'\s]+)/i.exec(seg);
    if (cd) { cwd = absOf(cd[1], cwd); continue; }
    const m = /\bgit\b((?:\s+(?:-[cC]\s+\S+|--[\w-]+(?:=\S+)?|-[a-zA-Z]))*)\s+([a-z][a-z-]*)\b(.*)$/.exec(seg);
    if (!m) continue;
    const gopts = m[1], sub = m[2], words = m[3].replace(/"|'/g, ' ').trim().split(/\s+/).filter(Boolean);
    const lw = words.map((w) => w.toLowerCase());
    const nonOpt = lw.filter((w) => !w.startsWith('-'));
    if (sub === 'checkout' || sub === 'switch') {
      const fi = lw.findIndex((w) => ['-b', '-c', '-B', '-C', '--create', '--force-create', '--orphan'].map((x) => x.toLowerCase()).includes(w));
      const forced = words.some((w) => w === '-B' || w === '-C' || w === '--force-create');
      if (fi >= 0) {
        const name = lw[fi + 1] || '';
        if (forced && name === L) return refuse(`git ${sub} ${words[fi]} ${landing} resets the landing branch`);
        const t = topAt(gopts, cwd); if (t) assumed.set(low(t), name);
      } else if (!lw.includes('--') && nonOpt.length === 1) {
        const t = topAt(gopts, cwd); if (t) assumed.set(low(t), nonOpt[0]);
      }
      continue;
    }
    if (sub === 'branch') {
      const moving = lw.some((w) => ['-f', '--force', '-m', '-M', '-c', '-C', '-d', '-D', '--delete', '--move', '--copy'].map((x) => x.toLowerCase()).includes(w));
      const listing = lw.some((w) => ['-l', '--list', '-a', '--all', '-r', '--remotes', '--contains', '--merged', '--no-merged', '--show-current', '-v', '-vv'].includes(w)) && !moving;
      if (nonOpt.includes(L) && !listing && (moving || nonOpt[0] === L)) return refuse(`git branch ${words.join(' ').slice(0, 60)} changes the landing branch`);
      continue;
    }
    if (sub === 'update-ref') {
      if (nonOpt.includes(refL) || nonOpt.includes(L)) return refuse(`git update-ref moves ${landing}`);
      continue;
    }
    if (sub === 'push' || sub === 'fetch') {
      if (nonOpt.some((w) => { const dst = w.includes(':') ? w.slice(w.lastIndexOf(':') + 1) : null; return dst === L || dst === refL; })) return refuse(`git ${sub} into ${landing}`);
      continue;
    }
    if (!/^(?:commit|merge|reset|rebase|cherry-pick|revert|pull|am)$/.test(sub)) continue;
    if (lw.some((w) => w === '--abort' || w === '--quit')) continue;
    const t = topAt(gopts, cwd);
    if (!t) continue;
    if (branchAt(t) === L) return refuse(`git ${sub} in ${low(t)}, which is on ${landing}`);
  }
  return null;
}

// ---- the lock (count-gate.mjs's form) ---------------------------------------------------------------------------------
function lock() {
  try { mkdirSync(LOGDIR, { recursive: true }); } catch {}
  const t0 = Date.now();
  for (;;) {
    try { mkdirSync(LOCK); return true; } catch (e) { if (e.code !== 'EEXIST' && e.code !== 'EPERM') return false; }
    try {
      if (Date.now() - statSync(LOCK).mtimeMs > LOCK_STALE_MS) {
        const gone = `${LOCK}.stale.${process.pid}.${Date.now()}`;
        renameSync(LOCK, gone);
        rmSync(gone, { recursive: true, force: true });
        continue;
      }
    } catch {}
    if (Date.now() - t0 > LOCK_WAIT_MS) return false;
    sleep(10);
  }
}
function unlock() { try { rmdirSync(LOCK); } catch {} }

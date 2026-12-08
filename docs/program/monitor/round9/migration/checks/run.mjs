// The floor checks runner of the session tool's move to Rust. Plain Node, nothing installed.
//   node docs/program/monitor/round9/migration/checks/run.mjs --level <1|2|3>
// Exit 0 only when every floor of that level holds; otherwise exit 1 and one line per failed check:
//   FAIL <id> floor <floor> found <value>
// A check that cannot run (a tool missing, the Rust program not built) is a failure with the reason as its value.
// Other flags: --list [--level n]  --only C-001,FM-09.grep  --target today|build (default build)  --gate  --fixture <dir>
//   --targets <file> (read in place of checks/targets.json)
//   --reader "<cmd>" (the Rust reader, prints JSON)  --base <commit> (for the added-lines checks)  --given-out  --extra <module>
// Lanes (step 2.0; drive.mjs, "Lanes", has the ports):
//   --lanes <1..4>  the page checks in that many lanes at once, each lane worker a run of this file through kit-queue in the
//     machine's lane-page queue (capacity 4). Phase P: the page checks that hold on any lane, side by side; the slot-1 worker
//     takes every check of the build (lane 1 only). Phase Q, on slot 1 alone once P has ended: the checks whose floor is a
//     frame or timing measure against today in the same run (QUIET), the fix group (shoot.mjs keeps Edge on 9339), every
//     check that is not a page check (some hold port 7419 or start the program), and any P check no worker took; C-035 last.
//     The results are merged in the registry's order and judged and recorded as one run. Without --lanes: as before.
//     With the build as target (step 5.0, lanes.mjs): C-044 is phase P's first unit, and the cargo checks run on one side lane
//     while it does (check-fast, 2 Dec: on whichever lanes claim them; before, C-044 was pinned to lane 1), unless a file of targets.json's build entry lies in cargo's target folder. par-windows (2 Dec): the
//     other page checks of the build run on lanes 2 to 4 meanwhile, each lane its own copy of the program in its own window
//     (drive.mjs, "Lanes"); the side lane takes page checks too once its cargo checks are done. QUIET and FIX: phase Q as before.
//   --failed-from <file>  run only the ids that failed in that file: a run record (runs/*.json; ids accepted by the owner
//     are left out) or the saved output of a run (its "FAIL <id> floor" lines). Its level is the record's unless --level is
//     given. Like --only, a partial run leaves no run record.
//   --lane <1..4>   run this process on that lane's ports (no queue: the caller answers for them)
//   --lane-worker <dir> --phase P|Q   (internal) a lane worker; its slot from CHECKS_LANE_LABEL (drive.mjs)
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { pathToFileURL } from 'node:url';
import { LANE, useLane, laneDir, slotOf } from './drive.mjs';
import { HERE, ROOT, MON, TOOL, RW, run, cannot, CannotRun, readJson, targets, useTargets, rel, sha } from './lib.mjs';
import { fixCheck, fixRun, layoutsCheck } from './behaviour.mjs';
import { dataCheck, waitCheck, linksCheck } from './data.mjs';
import { FM_CHECKS, testsNow, FM16_METADATA_ARGS } from './fm.mjs';
import { CARGO_IDS, COMPANION, SIDE, sideRefusal, marks, sideClaim, sideStart, sideDone, sideFence } from './lanes.mjs';
import { PAGE, BASELINE_IDS, c062build } from './page.mjs';
const TODAY_FILES = ['round9/tool/index.html', 'round9/tool/server.mjs', 'round9/tool/live/convert.mjs', 'round9/tool/live/asks.mjs', 'round9/tool/src/app.js', 'round9/tool/src/draw.js', 'build/snapshot.mjs'];   // CHECKS.md 2.6, under monitor/
import { MISC } from './misc.mjs';
import { checks as PV_CHECKS } from './pv-plan.mjs';
import { FP_PAGE, FP_CHECKS } from './fp-page.mjs';                         // the first page: C-091 to C-095 and the remade C-002 (fp-B4)
import { check as REST_READ } from './rest-read.mjs';                        // C-053, processor use at rest and a steady read (owner: r58-1010)
import { SCREENS, screenCheck, wordsCheck, c101b, c116 } from './screens-oracle.mjs';   // C-101 to C-116, the approved screens (ts-S1; owner: r58-1012)
import { check as TRUTH } from './truth.mjs';                               // C-090, never a guess shown as fact (fp-F1a)                        // the plan view, C-081 to C-086 (CHECKS.md 3.I; r58-0039)

const args = process.argv.slice(2), opts = {};
for (let i = 0; i < args.length; i++) if (args[i].startsWith('--')) { const k = args[i].slice(2); opts[k] = args[i + 1] && !args[i + 1].startsWith('--') ? args[++i] : true; }
// step 0.4 (folded): --targets <file> in place of checks/targets.json; a file that is not there stops the run (never a silent {})
if (opts.targets) { if (opts.targets === true || !fs.existsSync(opts.targets)) { console.log('FAIL --targets floor a readable targets file found ' + (opts.targets === true ? 'no file named' : 'no file at ' + opts.targets)); process.exit(1); } useTargets(opts.targets); }
// par-windows: --failed-from <file>, the ids that failed there (and the record's level), read before anything else
const failedFrom = (() => {
  if (!opts['failed-from']) return null;
  const f = opts['failed-from'], stop = (why) => { console.log('FAIL --failed-from floor a run record or run output with its failed ids found ' + why); process.exit(1); };
  if (f === true || !fs.existsSync(f)) stop(f === true ? 'no file named' : 'no file at ' + f);
  if (opts.only) stop('--only given too (give one of the two)');
  const text = fs.readFileSync(f, 'utf8'); let rec = null; try { rec = JSON.parse(text); } catch { /* the saved output of a run */ }
  if (rec) {
    if (!Array.isArray(rec.results)) stop('a JSON file with no results list');
    return { level: Number(rec.level) || null, ids: [...new Set(rec.results.filter((r) => r && !r.pass && !r.accepted).map((r) => String(r.id)))] };
  }
  const ids = [...new Set([...text.matchAll(/^FAIL (\S+) floor /gm)].map((m) => m[1]).filter((id) => !id.startsWith('--')))];
  return { level: null, ids };
})();
const level = opts.level ? Number(opts.level) : failedFrom && failedFrom.level ? failedFrom.level : null;
const ctx = { opts, target: opts.target || 'build', level };
// owner r58-0056 ("Yes, drop them"): the checks in checks/accepted.json still run and are shown as ACCEPTED with their owner
// record and what they found, but they are not counted (not in the totals, not in the exit code). Every other check counts.
// Each entry names an owner record; a list that cannot be read stops the run (never a silent empty list).
const ACCEPTED = (() => {
  const f = path.join(HERE, 'accepted.json'), m = new Map(); if (!fs.existsSync(f)) return m;
  const stop = (why) => { console.log('FAIL accepted.json floor a list of ids each with an owner record found ' + why); process.exit(1); };
  let j; try { j = JSON.parse(fs.readFileSync(f, 'utf8')); } catch (e) { stop(String(e.message || e)); }
  for (const a of (j && j.accepted) || []) { if (!a || typeof a.id !== 'string' || !/^r\d\d-\d{4}$/.test(String(a.record))) stop(JSON.stringify(a)); m.set(a.id, a); }
  return m;
})();
// owner: r58-0050: every program a check starts opens its window out of sight (main.rs, SESSION_TOOL_WINDOW); children inherit it
if (!process.env.SESSION_TOOL_WINDOW) process.env.SESSION_TOOL_WINDOW = 'background';
if (opts.lane) await useLane(Number(opts.lane) - 1);
if (LANE.error) { console.log('FAIL --lane floor a lane of 1 to 4 found ' + LANE.error); process.exit(1); }

// ---- the registry: every C-id of CHECKS.md and every FM check of FAILURE-MODES.md
const checks = [];
const add = (id, levels, floor, title, fn, kind = 'auto') => checks.push({ id, levels, floor, title, run: fn, kind });
function needBuild() {                                                      // the page checks of a build need its program
  if (ctx.target === 'today') return;
  const b = targets().build || {};
  if (!b.exe) cannot('not built: the Rust program is not built (targets.json build.exe is empty)');
  if (!fs.existsSync(b.exe)) cannot('not built: ' + b.exe + ' does not exist');
}
// RCHK2: the bodies are in page.mjs (page checks) and misc.mjs (the others); called as c.run(ctx), so `this` is the check.
const BODIES = { ...PAGE, ...FP_PAGE, ...MISC };
const pageTodo = (needs) => async function (c) {
  const id = this && this.id;
  if (c.baseline === undefined) { c.baselineFile = c.opts['baseline-file'] || path.join(HERE, 'baseline.json'); c.baseline = readJson(c.baselineFile, null); }
  if (!BODIES[id]) { needBuild(); cannot('check body not written: needs ' + needs); }
  if (!MISC[id]) needBuild();
  return BODIES[id](c);
};
const B = [1, 2], A = [1, 2, 3];

add('C-001', B, '11 of 11 as wanted, 0 page errors', 'The wheel with one session open', (c) => fixCheck(c, 'C-001'));
// fp-B4: remade with the new controls (R-002 and R-015 as approved, owner: fp1-0011): the switch, Narrower, a box and Esc
add('C-002', B, '12 of 12 as wanted, 0 page errors', 'The step buttons', pageTodo('the remade steps of fp-page.mjs'));
add('C-003', B, '0 overlaps in all 10 walks', 'Result labels cover nothing', (c) => fixCheck(c, 'C-003'));
add('C-004', B, '0 overlaps in 3 sweeps; slowest frame and frames over 34 ms no worse than today in the same run (r57-0083)', 'Frames while labels show', (c) => fixCheck(c, 'C-004'));
add('C-005', B, 'each step as wanted', 'Clicks and keys', pageTodo('the `checks` group of shoot.mjs, which prints only, turned into judged steps'));
add('C-006', B, 'at 1870: no slower frame, no more over 34 ms or missed refreshes than today in the same run (r57-0083); 800 x 600: 0 over 34 ms', 'Frames while the view changes', pageTodo('perf() readings with the pass conditions of CHECKS.md'));
add('C-007', B, 'waiting and working counts drop by one; Undo; notice not empty', 'Answer and stop in place', pageTodo('the `ops` group of shoot.mjs, judged'));
add('C-008', B, 'a to e as stated; at least 4 panes', 'The side panel with files', pageTodo('the `side` group of shoot.mjs, judged'));
add('C-009', B, '1 pane naming the hook, each time', 'The side panel with a hook', pageTodo('the `side` group of shoot.mjs, judged'));
add('C-010', B, 'each failure opens a pane with the "what it failed on" text', 'A failure tag opens what failed', pageTodo('the `side` group of shoot.mjs, judged'));
add('C-011', B, 'the frame floor of C-006 with a pane open (against today in the same run, r57-0083)', 'Frames with the panel open', pageTodo('perf() readings with a pane open'));
add('C-012', B, 'a to d as stated', 'The wheel goes where the cursor is', pageTodo('the `side` group of shoot.mjs, judged'));
add('C-013', B, 'a to e as stated', 'The dragged box', pageTodo('the `side` group of shoot.mjs, judged; d and e new'));
add('C-014', B, '0 page errors (result recorded)', 'A box in History', pageTodo('the `side` group of shoot.mjs'));
add('C-015', B, 'scale >= 0.95 at 800 x 600; no sideways scroll', "The pane's size, 800 x 600", pageTodo('state().scale readings at 800 x 600'));
add('C-016', B, 'scale >= 0.95 beside the panel; every hook on show', 'Beside the panel at 1870', pageTodo('the `disk` probe on the served page'));
add('C-017', B, 'each state equals the baseline; label names BR2 and refused', 'The views and the arrow', pageTodo('the `main` group of shoot.mjs, judged, and baseline.json'));
add('C-018', B, 'lines + outlined + folded = linked; no line crosses a box', "One file's links", pageTodo('geometry test of the link lines'));
add('C-019', B, 'each jump reaches the baseline target', 'Jump by name', pageTodo('the `checks` group of shoot.mjs, judged'));
add('C-020', B, '88 of 88 layouts clean', 'Every layout runs clean', (c) => {
  if (c.level === 2 && !(targets().build || {}).wasmLayoutCmd) cannot('not built: level 2 runs the same 88 layouts through the Rust layout (targets.json build.wasmLayoutCmd)');
  return layoutsCheck();
});
add('C-021', B, "the build's set contains the baseline's set", 'Nothing dropped', pageTodo('baseline.json and the state list'));
add('C-022', B, 'smallest text >= 11.9 px, scale >= 0.95 (r57-0083)', 'Smallest text', pageTodo('text size readings in each state'));
add('C-023', B, 'scrollWidth <= clientWidth + 1', 'No sideways scroll', pageTodo('scroll readings in each state'));
add('C-024', A, '0 page errors, 0 panics', 'No page error, no panic', async (c) => {
  if (c.target === 'build') {
    needBuild(); const lf = (targets().build || {}).logFile; if (!lf || !fs.existsSync(lf)) cannot('not built: no program log (targets.json build.logFile) to search for "panicked at"');
    const n = (fs.readFileSync(lf, 'utf8').match(/panicked at/g) || []).length; if (n) return { value: n + ' panics in the log', pass: false };
  }
  const text = (await fixRun(c)).text, e = (text.match(/PAGE ERROR/g) || []).length;
  return { value: e + ' page errors', pass: e === 0 };
});
add('C-025', B, 'arrows in the air <= the cap', 'Arrows at once', pageTodo('the cap from the data and a count at each minute'));
add('C-026', B, 'calls in flights and folds = calls in the data', 'No call lost', pageTodo('schedule() sums against the data'));
add('C-027', B, 'page height <= the baseline', 'Height of the live Now page', pageTodo('baseline.json and a live target'));
add('C-028', B, 'lines <= the baseline in each state', 'Lines on the picture', pageTodo('baseline.json and line counts'));
add('C-029', B, 'every node moved <= 0.5 px', 'No jumps on refresh', pageTodo('a live target on a fixture copy'));
add('C-030', A, 'every fact of today.json is in build.json', 'The new reader yields at least today\'s facts', dataCheck);
add('C-031', A, 'the same waits, questions and flags', 'Who waits', waitCheck);
add('C-032', A, 'every item of /fail is in the build\'s answer', 'What failed, in words', pageTodo('the /fail route of both servers on the fixture'));
add('C-033', A, "every link pair and read/write of today's files is in the build's", 'Reads, writes and links', linksCheck);
add('C-034', B, '0 page errors; the fixture day on the page; empty fixture draws no session', 'Any day', pageTodo('the after and empty fixtures and a live target'));
add('C-035', A, '0 fixture files changed; nothing changed under the repository outside checks/', 'The reader only reads', async (c) => {
  if (!c.fixtureBefore) cannot('no fixture: nothing to hash (give --fixture <dir>)');
  const after = hashDir(c.fixtureDir), bad = []; for (const [f, h] of Object.entries(c.fixtureBefore)) if (after[f] !== h) bad.push(f);
  return { value: bad.length + ' fixture files changed' + (bad.length ? ' (' + bad.slice(0, 3).join(', ') + ')' : ''), pass: bad.length === 0 };
});
add('C-040', A, 'median of five reads <= the slowest of five of today in the same run (r57-0083)', 'Reading time', pageTodo('baseline.json, five timed reads of each reader'));
add('C-041', A, 'to the event: median of five <= 20 ms, the line of the design of tr-U2 (tr-U14, r58-1014); to the page: median of five <= the slowest of five of today in the same run (r57-0083)', 'A hook call reaches the page', pageTodo('a live target and a hook log copy'));
add('C-042', B, 'a new helper shows within 40 s', 'The session tree is fresh', pageTodo('a live target and a transcript copy'));
add('C-043', B, 'median of five starts <= the slowest of five of today in the same run (r57-0083)', 'Start-up', pageTodo('baseline.json, five timed starts'));
add('C-044', B, 'median and largest working set <= the largest of today in the same run (r57-0083)', 'Memory', pageTodo('baseline.json and a 10-minute run'));
// owner: r58-1010 (2026-12-08): the suite was blind to processor use at rest; rest-read.mjs has the floors and their sources
add('C-053', B, 'at rest under 3 % of one core over 30 s with 0 bytes appended; after one appended line, bytes read at most the line + 4,160 + the side files', 'Rest and a steady read', (c) => { needBuild(); return REST_READ(c); });
add('C-045', B, 'at most 94,709,377 bytes; a pane page at most 500,000', 'Size', () => {
  const d = (targets().build || {}).installedDir; if (!d || !fs.existsSync(d)) cannot('not built: no installed folder (targets.json build.installedDir)');
  let n = 0; const sum = (p) => { for (const e of fs.readdirSync(p, { withFileTypes: true })) { const f = path.join(p, e.name); if (e.isDirectory()) sum(f); else n += fs.statSync(f).size; } }; sum(d);
  return { value: n + ' bytes', pass: n <= 94709377 };
});
add('C-046', A, '5 of 5 refused, 3 of 3 refused, loopback only, VS Code shim as stated', 'Safe reading and local only', pageTodo('the Rust server running'));
add('C-047', A, '0 hits for identifiers and paths; no source files given but one relay mod to 127.0.0.1 with the mod calls only (owner: r57-0086)','The code is not exposed', pageTodo('the installed folder and the plugin folder'));
add('C-048', A, 'one command installs and starts, no node or python', 'One step to install and start', pageTodo('Windows Sandbox (his word first, F-10) and the installer'));
add('C-049', A, 'the sample project shows two sessions and two hooks', 'Works for another person', pageTodo('Windows Sandbox and the sample project'));
// l2-fin-close (owner r58-0055): Node 24 takes no folder after --test (it answered "Cannot find module"), and its default
// reporter prints "pass N" without the "# " the count is read by. So the hook tests are named by their glob and printed as TAP,
// whose count lines are "# pass N" and "# fail N" (130 and 0 for node and for HOOK_BIN on 1 Dec, rust-handback/l3-fin-hooks.md).
const HOOK_TESTS = ['--test', '--test-reporter=tap', '.claude/hooks/*.test.mjs'];
add('C-050', [3], 'every hook test passes; the count >= the baseline', 'The hook tests pass against the Rust program', () => {
  const r = run(process.execPath, HOOK_TESTS, { timeout: 600e3 }), pass = Number((/# pass (\d+)/.exec(r.out) || [])[1]), fail = Number((/# fail (\d+)/.exec(r.out) || [])[1]);
  if (!(pass >= 0)) cannot('the hook tests printed no count');
  const hb = (targets().build || {}).hookBin; if (!hb) cannot('not built: HOOK_BIN (the Rust hooks program; targets.json build.hookBin); the tests alone pass ' + pass + ', fail ' + fail);
  const r2 = run(process.execPath, HOOK_TESTS, { timeout: 600e3, env: { HOOK_BIN: hb } }), p2 = Number((/# pass (\d+)/.exec(r2.out) || [])[1]), f2 = Number((/# fail (\d+)/.exec(r2.out) || [])[1]);
  return { value: 'node pass ' + pass + ', fail ' + fail + '; Rust pass ' + p2 + ', fail ' + f2, pass: f2 === 0 && p2 >= pass };
});
add('C-051', [3], 'decision, exit code and reason equal for 100% of recorded inputs', 'The same decisions on real inputs', pageTodo('a corpus of recorded hook inputs (F-05) and the Rust hooks program'));
add('C-052', [3], 'per group, median of five (median and p95) <= the slowest of five of today in the same run (r57-0083)', 'Cost per tool call', pageTodo('baseline.json and 50 recorded inputs per group'));
// C-060 to C-062 rewritten 2026-12-08 (CHECKS.md 3.J, r58-1012; ts-S7): C-060 on the screens fixture (Q1 what needs you now,
// Q2 what is working, Q3 what happened while you were away, Q4 which calls were refused and did they pass later, Q5 find the
// session about the lost genetics texts typed with a wrong letter and open it); C-061 beside the fourteen pictures
// (docs/program/session-tool-picture-2026-12-08/shots/); C-062 (a) on Now and the four views, (b) against the fourteen pictures.
add('C-060', B, 'Q1 to Q4 right, Q5 one click each', 'The stranger test (the screens fixture: needs you, working, away, refused, find)', null, 'person');
add('C-061', B, 'his yes, his words recorded', 'His look (the first working build beside the fourteen pictures)', null, 'person');
add('C-062', B, '0 table elements on Now and the four views (a); none seen (b, a person, the fourteen pictures as reference)', 'What must never come back', () => {
  if (ctx.target === 'build') needBuild();
  if (ctx.target === 'build') return c062build(ctx);                         // RCHK3: the build's served page, counted in the page
  const html = fs.readFileSync(path.join(TOOL, 'index.html'), 'utf8'), n = (html.match(/<table\b/g) || []).length; return { value: n + ' table elements in the page', pass: n === 0 };
});
add('C-062.b', B, 'none of SRS section 8 seen', 'What must never come back (b)', null, 'person');
// ts-S1 (owner: r58-1012, "Yes, these" to the fourteen pictures): the approved screens against the screens oracle (CHECKS.md
// 3.J). Level 2: the screens are the picture's. A build with no screen export fails each with that reason (today's build: all).
for (const s of SCREENS) add(s.check, [2], s.floor, 'Screen ' + s.n + ': ' + s.title, (c) => screenCheck(s.n, c));
add('C-101.b', [2], 'what needs him lies within the first 1,050 px of Now at 1870 x 1050', 'What needs him is in view', (c) => { needBuild(); return c101b(c); });   // body: ts-S22
add('C-115', [2], 'on 01, 12, 13 and 14 each status word counted as the screens oracle', 'The status words', (c) => wordsCheck(c));
add('C-116', [2], 'each screen with the hook logs, the app records, the state files or the briefs removed: 0 errors, what rests on them not known', "Anyone's Claude Code", (c) => c116(c));   // body: ts-S22 (the reader on four copies of the screens fixture, the Wasm pair's screens)
add('C-063', A, 'the answer is in the transcript, the stop ends the turn', 'Answer and stop reach the session', null, 'person');
add('C-064', B, 'the VS Code button opens the file at its line', 'VS Code', null, 'person');
// fp-B4: the first page (FIRST-PAGE-ORCH.md (c) F1b; SRS R-090, R-093, R-013, R-041, R-094, R-009)
add(TRUTH.id, TRUTH.levels, TRUTH.floor, TRUTH.title, TRUTH.run);
for (const f of FP_CHECKS) add(f.id, B, f.floor, f.title, pageTodo('fp-page.mjs'));
add('C-070', A, 'every FM-nn of FAILURE-MODES.md with a check has one in fm.mjs', 'Every failure-mode check exists', () => {
  const missing = fmMissing(); return { value: missing.length + ' failure modes without a check' + (missing.length ? ' (' + missing.join(', ') + ')' : ''), pass: missing.length === 0 };
});
for (const f of FM_CHECKS) add(f.id, f.levels, 'passes as FAILURE-MODES.md writes it', f.title, f.run);
for (const c of PV_CHECKS) add(c.id, c.levels, c.floor, c.title, c.run);     // run at level 2's gate (unit pv-view-2)
if (opts.extra) { const m = await import(pathToFileURL(path.resolve(String(opts.extra))).href); for (const c of m.checks) if (!checks.some((k) => k.id === c.id)) checks.push({ kind: 'auto', floor: 'test', title: 'test', ...c }); }

// the FM ids of FAILURE-MODES.md that have a check (its "Checks" lines) and are not in fm.mjs
export function fmMissing() {
  const text = fs.readFileSync(path.join(HERE, '..', 'FAILURE-MODES.md'), 'utf8'), have = new Set(FM_CHECKS.map((f) => f.id)), miss = [];
  for (const m of text.matchAll(/`(FM-\d\d\.[a-z]+)`/g)) if (!have.has(m[1]) && !miss.includes(m[1])) miss.push(m[1]);
  for (const m of text.matchAll(/^### (FM-\d\d)\b/gm)) if (![...have].some((h) => h.startsWith(m[1] + '.')) && !miss.includes(m[1])) miss.push(m[1]);
  return miss;
}
function hashDir(dir) { const o = {}; const go = (p) => { for (const e of fs.readdirSync(p, { withFileTypes: true })) { const f = path.join(p, e.name); if (e.isDirectory()) go(f); else o[path.relative(dir, f)] = sha(fs.readFileSync(f)); } }; go(dir); return o; }

// ---- lanes (step 2.0): which check may run where
// LANE_IDS: the page checks (they reach the page through drive.mjs, whose ports are the lane's). FIX: the fix group (shoot.mjs,
// Edge on 9339, the target on targets.json's port; one run shared by the four). QUIET: a frame or timing floor against today in
// the same run, so measured with no other lane running (a load on one side only would move the floor). par-windows (2 Dec):
// with the build as target the page checks outside QUIET and FIX run on every lane, each lane its own copy of the program in
// its own window (drive.mjs, "Lanes"; before, every check of the build ran on lane 1, as one copy could run and its server in
// headless Edge on lane 3 gave C-025 another result than its window on 30 Nov); the cargo checks run on one side lane while
// another lane runs C-044 (step 5.0, lanes.mjs; check-fast: any lane). Phase Q reports how long it waited for lane 1 and
// which run held it (check-fast).
const FIX = ['C-001', 'C-003', 'C-004', 'C-024'];                              // fp-B4: C-002 left the fix group (fp-page.mjs)
const QUIET = new Set([...FIX, 'C-006', 'C-011', 'C-013', 'C-041', 'C-043']);
// C-053 (owner: r58-1010) starts the program on the lane's ports like a page check; a process's own CPU time and bytes read
// are its own, so it may run on any lane (on lanes 2 to 4 beside a copy on lane 1, never on that copy's one-copy port)
const LANE_IDS = new Set([...FIX, ...Object.keys(PAGE), ...Object.keys(FP_PAGE), 'C-032', 'C-046', 'C-053', 'C-062']);
// why id may not run on this process's lane (null: it may)
function laneRefusal(id, side = false) {
  if (LANE.slot === 0) return null;
  if (side && ctx.target !== 'today' && CARGO_IDS.includes(id)) return null;   // step 5.0: the side unit beside lane 1's C-044
  if (!LANE_IDS.has(id)) return 'lane ' + (LANE.slot + 1) + ': ' + id + ' is not a page check; it runs on lane 1 only';
  if (FIX.includes(id)) return 'lane ' + (LANE.slot + 1) + ': the fix group drives Edge on 9339 and the target on its own port; it runs on lane 1 only';
  if (QUIET.has(id)) return 'lane ' + (LANE.slot + 1) + ': ' + id + ' measures frames or time against today, so it runs on lane 1 with no other lane running';
  return null;
}
// kit-queue from this checkout, else from the main checkout (step 5.0: a unit's copy has no build folder of the kit, and
// shares the machine's queue, as it shares the lane-page folder below)
const KITQ_REL = ['harness-kit', 'rust', 'target', 'release', process.platform === 'win32' ? 'kit-queue.exe' : 'kit-queue'];
const KITQ = (() => {
  const own = path.join(ROOT, ...KITQ_REL); if (!opts.lanes || fs.existsSync(own)) return own;
  const g = run('git', ['rev-parse', '--path-format=absolute', '--git-common-dir'], { timeout: 20e3 }).out.trim();
  return g ? path.join(path.dirname(g), ...KITQ_REL) : own;
})();
// the lane-page queue lives in the main checkout (a unit's copy shares the machine's lanes)
function mainLaneDir() {
  if (process.env.CHECKS_LANE_DIR) return process.env.CHECKS_LANE_DIR;
  const g = run('git', ['rev-parse', '--path-format=absolute', '--git-common-dir'], { timeout: 20e3 }).out.trim();
  return g ? path.join(path.dirname(g), '.harness', 'lane-page') : laneDir();
}
// the worker's arguments: this run's own, less the lane flags
function passArgs() {
  const a = []; for (const [k, v] of Object.entries(opts)) { if (['lanes', 'lane', 'lane-worker', 'phase'].includes(k)) continue; a.push('--' + k); if (v !== true) a.push(String(v)); }
  return a;
}
// one lane worker through kit-queue; resolves to its exit code
function startWorker(dir, laneQ, phase, label, o) {
  const log = path.join(dir, 'log-' + label + '.txt'), fd = fs.openSync(log, 'a');
  const p = spawn(KITQ, ['--dir', laneQ, '--label', label, '--heap', '4096', '--timeout-s', String(o.timeout), '--max-timeout-s', String(o.timeout), '--wait-s', String(o.wait), '--',
    process.execPath, path.join(HERE, 'run.mjs'), ...passArgs(), '--lane-worker', dir, '--phase', phase],
  { cwd: process.cwd(), env: { ...process.env, CHECKS_LANE_LABEL: label, CHECKS_LANE_DIR: laneQ }, stdio: ['ignore', fd, fd], windowsHide: true });
  return new Promise((res) => { p.on('error', () => res(127)); p.on('exit', (code) => { fs.closeSync(fd); res(code === null ? 1 : code); }); });
}
async function lanesRun(list) {
  const n = Number(opts.lanes);
  const stop = (why) => { console.log('FAIL --lanes floor ' + why); process.exit(1); };
  if (!(n >= 1 && n <= 4)) stop('1 to 4 lanes found ' + opts.lanes);
  if (!fs.existsSync(KITQ)) stop('kit-queue (the lane queue) found nothing at ' + KITQ);
  const laneQ = mainLaneDir(); fs.mkdirSync(laneQ, { recursive: true });
  const cap = run(KITQ, ['--dir', laneQ, '--capacity', '4'], { timeout: 20e3 }); if (cap.code !== 0 || cap.out.trim() !== '4') stop('lane-page capacity 4 found ' + (cap.out + cap.err).trim());
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-lanes-')), todo = path.join(dir, 'todo');
  fs.mkdirSync(todo); fs.mkdirSync(path.join(dir, 'took'));
  if (ctx.fixtureBefore) fs.writeFileSync(path.join(dir, 'fixture-before.json'), JSON.stringify(ctx.fixtureBefore));
  // step 5.0: with the build as target, the cargo checks of this level go to one side lane beside C-044 (lanes.mjs)
  let side = [], sideWhy = '';
  if (ctx.target !== 'today' && n > 1) {
    const ids = CARGO_IDS.filter((id) => list.some((c) => c.id === id));
    if (!ids.length) sideWhy = 'no cargo check in this level';
    else if (!list.some((c) => c.id === COMPANION)) sideWhy = COMPANION + ' is not in this run';
    else {
      const md = run('cargo', FM16_METADATA_ARGS, { cwd: RW, timeout: 120e3 }); let td = null; try { td = JSON.parse(md.out).target_directory || null; } catch { /* td stays null */ }
      sideWhy = sideRefusal(targets().build, td) || '';
      if (!sideWhy) side = ids;
    }
  }
  // check-fast (2 Dec, the owner's "do it"): C-044 is pinned to no lane. par-windows pinned it to lane 1; when another run
  // held lane 1 all through phase P, C-044 went to phase Q and ran after everything else (its level 2 run: 701 s there). Its
  // floor compares working sets of processes: on any lane the program is a copy of its own (drive.mjs, "Lanes") and today's
  // tool has its own server and Edge profile, so every lane measures the same. It is phase P's first unit (the longest check
  // first), taken by whichever lane claims it first; the side lane's cargo checks run beside it as before (side.json names
  // its unit, so the worker that does not hold it can tell).
  const inPage = (c) => LANE_IDS.has(c.id) && !QUIET.has(c.id), inP = (c) => inPage(c) || side.includes(c.id);
  const P = [...list.filter((c) => inPage(c) && c.id === COMPANION), ...list.filter((c) => inPage(c) && c.id !== COMPANION)];
  P.forEach((c, i) => fs.writeFileSync(path.join(todo, String(i).padStart(3, '0') + '.json'), JSON.stringify({ ids: [c.id] })));
  if (side.length) fs.writeFileSync(path.join(dir, SIDE), JSON.stringify({ ids: side, unit: '000.json' }));
  console.log('lanes: ' + n + ' at once in ' + laneQ + '; phase P ' + P.length + ' page checks' + (side.length ? ' and ' + side.length + ' cargo checks on a side lane beside ' + COMPANION : '') + ', then phase Q on lane 1 alone; logs in ' + dir);
  if (ctx.target !== 'today' && n > 1) console.log('lanes: the build: one copy of the program per lane, each in its own window' + (side.length ? '' : ' (no side lane: ' + sideWhy + ')'));
  const tag = 'checks-' + process.pid;
  // one start at a time: the next worker starts once the last one's slot names it (up to 10 s). Four kit-queue starts at
  // once broke one stale slot together on 30 Nov and three of them took slot 1 (kit-queue's stale check and its removal are
  // two steps); the two workers whose label was gone stopped at once, as LANE.error makes them
  const ws = [];
  const units = P.length + (side.length ? 1 : 0);
  for (let k = 0; k < Math.min(n, Math.max(1, units)); k++) {
    const label = tag + '-p' + (k + 1); ws.push(startWorker(dir, laneQ, 'P', label, { timeout: 7200, wait: 120 }));
    for (let i = 0; i < 40 && slotOf(label, laneQ) === null; i++) await new Promise((r) => setTimeout(r, 250));
  }
  const codes = await Promise.all(ws);
  console.log('phase P ended (' + Math.round((Date.now() - t00) / 1000) + ' s; workers exit ' + codes.join(', ') + ')');
  // phase Q: the rest in the registry's order (C-035 last), with the P checks no worker took
  const left = new Set(); for (const f of fs.readdirSync(todo)) if (!fs.existsSync(path.join(dir, 'took', f + '.claim'))) for (const id of JSON.parse(fs.readFileSync(path.join(todo, f), 'utf8')).ids) left.add(id);
  // the side unit: whatever has no result (never claimed, given back, or its lane ended early) runs on lane 1 in phase Q
  if (side.length) {
    const have = new Set(); for (const f of fs.readdirSync(dir).filter((x) => /^res-.*\.jsonl$/.test(x))) for (const l of fs.readFileSync(path.join(dir, f), 'utf8').split('\n').filter(Boolean)) have.add(JSON.parse(l).id);
    for (const id of side) if (!have.has(id)) left.add(id);
    console.log('side lane: ' + side.filter((id) => have.has(id)).length + ' of ' + side.length + ' cargo checks ran beside ' + COMPANION + (side.some((id) => !have.has(id)) ? '; the rest go to phase Q' : ''));
  }
  const Q = list.filter((c) => !inP(c) || left.has(c.id)).map((c) => c.id);
  fs.writeFileSync(path.join(dir, 'q.json'), JSON.stringify(Q));
  if (Q.length) {
    const end = Date.now() + 2400e3, q0 = Date.now(); let k = 0, code;
    do { code = await startWorker(dir, laneQ, 'Q', tag + '-q' + (++k), { timeout: 14400, wait: 900 }); if (code === 3) await new Promise((r) => setTimeout(r, 15e3)); } while (code === 3 && Date.now() < end);
    // check-fast: how long this run waited for lane 1, and which run held it (the Q workers that got another lane wrote
    // lane 1's holder from the queue's slot-0/owner.json before leaving; the one that got lane 1 wrote when it began)
    const began = Number(fs.existsSync(path.join(dir, 'q-start')) ? fs.readFileSync(path.join(dir, 'q-start'), 'utf8') : 0);
    const held = new Map(); if (fs.existsSync(path.join(dir, 'q-held.jsonl'))) for (const l of fs.readFileSync(path.join(dir, 'q-held.jsonl'), 'utf8').split('\n').filter(Boolean)) { try { const o = JSON.parse(l).holder; if (o && o.label && !held.has(o.label)) held.set(o.label, o); } catch { /* a line cut short */ } }
    laneWait = { seconds: Math.round(((began || Date.now()) - q0) / 1000), heldBy: [...held.values()].map((o) => ({ label: o.label, pid: o.pid, since: o.t })) };
    console.log('phase Q: waited ' + laneWait.seconds + ' s for lane 1' + (held.size ? ', held by ' + laneWait.heldBy.map((o) => o.label + ' (pid ' + o.pid + ', since ' + o.since + ')').join(', ') : ', held by no other run'));
    console.log('phase Q ended (' + Math.round((Date.now() - t00) / 1000) + ' s; ' + k + ' start' + (k > 1 ? 's' : '') + ', last exit ' + code + (code === 3 ? ': lane 1 was never free' : '') + ')');
  }
  const got = new Map();
  for (const f of fs.readdirSync(dir).filter((x) => /^res-.*\.jsonl$/.test(x))) for (const l of fs.readFileSync(path.join(dir, f), 'utf8').split('\n').filter(Boolean)) { const r = JSON.parse(l); got.set(r.id, r); }
  return list.map((c) => got.get(c.id) || { id: c.id, floor: c.floor, value: 'did not run (no lane gave a result; logs in ' + dir + ')', pass: false, ms: 0 });
}
// a lane worker: phase P takes one check at a time from <dir>/todo (a claim file made with O_EXCL in <dir>/took claims it; lane 1 takes the -p1 ones first, the
// other lanes never take them); phase Q runs <dir>/q.json in order on lane 1 and exits 3 on any other lane
async function laneWorker(dir, phase) {
  const label = process.env.CHECKS_LANE_LABEL || 'x', out = path.join(dir, 'res-' + label + '.jsonl');
  const say = (r) => { fs.appendFileSync(out, JSON.stringify({ ...r, lane: LANE.slot + 1 }) + '\n'); console.log('lane ' + (LANE.slot + 1) + ' ' + (r.accepted ? 'accepted (owner ' + r.accepted + ', not counted)' : r.pass ? 'holds' : 'FAIL') + ' ' + r.id + ' in ' + Math.round(r.ms / 1000) + ' s: ' + String(r.value).replace(/\s+/g, ' ').slice(0, 200)); };
  console.log('lane worker ' + label + ' phase ' + phase + ' on lane ' + (LANE.slot + 1) + ' (server port ' + LANE.server + ', Edge port ' + LANE.edge + ')' + (LANE.error ? ': ' + LANE.error : ''));
  if (LANE.error) return 4;
  if (phase === 'Q') {
    if (LANE.slot !== 0) {   // check-fast: lane 1's holder, for the run's report of its wait
      const o = readJson(path.join(process.env.CHECKS_LANE_DIR || laneDir(), 'slot-0', 'owner.json'), null);
      fs.appendFileSync(path.join(dir, 'q-held.jsonl'), JSON.stringify({ at: new Date().toISOString(), lane: LANE.slot + 1, holder: o }) + '\n');
      return 3;
    }
    fs.writeFileSync(path.join(dir, 'q-start'), String(Date.now()));
    const fb = readJson(path.join(dir, 'fixture-before.json'), null); if (fb) ctx.fixtureBefore = fb;
    for (const id of readJson(path.join(dir, 'q.json'), [])) say(await runOne(checks.find((c) => c.id === id)));
    return 0;
  }
  const todo = path.join(dir, 'todo'), sideUnit = readJson(path.join(dir, SIDE), null);
  // step 5.0: a side lane takes the side unit (the build's cargo checks) while another lane runs C-044; par-windows: then, as
  // every lane that did not get it, the page checks. check-fast: C-044 runs on whichever lane claims its unit first (the
  // first file of todo, named in side.json), and a lane that finds it claimed by another tries the side unit before
  // anything else; any lane may be the side lane, lane 1 too
  let sideTried = !(sideUnit && sideUnit.unit);
  const companionElsewhere = () => { try { return fs.readFileSync(path.join(dir, 'took', sideUnit.unit + '.claim'), 'utf8') !== label; } catch { return false; } };
  for (;;) {
    if (!sideTried && companionElsewhere()) {
      sideTried = true;
      if (await sideClaim(dir, label)) { for (const id of sideUnit.ids) say(await runOne(checks.find((c) => c.id === id), true)); sideDone(dir); }
      continue;
    }
    const names = fs.readdirSync(todo).filter((f) => !fs.existsSync(path.join(dir, 'took', f + '.claim')) && (LANE.slot === 0 ? true : !f.includes('-p1'))).sort((a, b) => (LANE.slot === 0 ? Number(b.includes('-p1')) - Number(a.includes('-p1')) : 0) || a.localeCompare(b));
    if (!names.length) return 0;
    let unit = null;
    // a rename claimed one check twice on 30 Nov (two lanes ran C-018); an exclusive create cannot
    for (const f of names) { try { fs.writeFileSync(path.join(dir, 'took', f + '.claim'), label, { flag: 'wx' }); unit = JSON.parse(fs.readFileSync(path.join(todo, f), 'utf8')); break; } catch { /* another lane took it */ } }
    if (!unit) continue;
    const companion = !!(sideUnit && sideUnit.unit) && unit.ids[0] === COMPANION;
    if (companion) { sideTried = true; sideStart(dir); }
    for (const id of unit.ids) say(await runOne(checks.find((c) => c.id === id)));
    if (companion) {   // past C-044: no new claim, and no cargo beside what follows on this lane
      const s = await sideFence(dir, (l) => slotOf(l, process.env.CHECKS_LANE_DIR || laneDir()) !== null);
      if (fs.existsSync(marks(dir).claim)) console.log('lane ' + (LANE.slot + 1) + ' past ' + COMPANION + (s ? ', waited ' + s + ' s for the side lane' : ''));
    }
  }
}

// ---- the command line
const forLevel = (c) => level === null || c.levels.includes(level);
if (opts.list) {
  for (const c of checks.filter(forLevel)) console.log(c.id.padEnd(16), 'levels ' + c.levels.join(',').padEnd(6), c.kind === 'person' ? 'person' : 'auto  ', c.title, '| floor: ' + c.floor);
  process.exit(0);
}
if (opts['tests-at-base']) { console.log(JSON.stringify(testsNow(), null, 1)); process.exit(0); }   // step 0.4: FM-02.count's numbers, for budgets.json testsAtBase
if (opts.baseline) process.exit(await baselineRun());
// RCHK3: --baseline (CHECKS.md 2.6) runs the "no worse than today" checks on today's tool and writes their measures:
//   --baseline [--only <ids>] [--fixture <dir>] [--out <file>] [--minutes <n>]
// to --out (default checks/baseline.json, never replaced: that needs his approve). With --only, the measures are added to an
// --out file made from the same today's files and the same fixture, so the long run can go in parts. Not done here: the
// comparison with tool/NOTES.md and the reference shots of section 4 (listed in README.md).
async function baselineRun() {
  ctx.target = 'today'; ctx.baselineMode = true;
  const def = path.join(HERE, 'baseline.json'), out = path.resolve(String(opts.out || def)), ids = opts.only ? String(opts.only).split(',') : BASELINE_IDS;
  const off = ids.filter((i) => !BASELINE_IDS.includes(i)); if (off.length) { console.log('FAIL --baseline floor ids of baseline checks found not baseline checks: ' + off.join(', ')); return 1; }
  const files = {}; for (const f of TODAY_FILES) { const p = path.join(MON, f); files[f] = fs.existsSync(p) ? sha(fs.readFileSync(p)) : null; }
  const fxDir0 = opts.fixture || process.env.CHECKS_FIXTURE || readJson(path.join(HERE, 'config.json'), {}).fixture;
  const fixture = fxDir0 && fs.existsSync(path.join(fxDir0, 'fixture.json')) ? path.basename(path.resolve(fxDir0)) + ' ' + sha(fs.readFileSync(path.join(fxDir0, 'fixture.json'))).slice(0, 12) : null;
  if (fxDir0 && fs.existsSync(fxDir0)) ctx.fixtureDir = fxDir0;
  let rec = { made: new Date().toISOString(), files, fixture, values: {} };
  if (fs.existsSync(out)) {
    if (out === def) { console.log('FAIL --baseline floor a new baseline.json found checks/baseline.json exists: replacing it needs his approve (CHECKS.md 2.6)'); return 1; }
    const old = readJson(out, null);
    if (!old || JSON.stringify(old.files) !== JSON.stringify(files) || old.fixture !== fixture) { console.log('FAIL --baseline floor the same today\'s files and fixture found ' + rel(out) + ' was made from others: give a new --out'); return 1; }
    rec = { ...old, values: { ...old.values } };
  }
  let bad = 0;
  for (const id of ids) {
    const c = checks.find((x) => x.id === id), t0 = Date.now(); let r;
    try { r = await c.run(ctx); } catch (e) { r = { value: 'did not run (' + (e && e.message ? e.message : e) + ')', pass: false }; }
    if (!r.pass || r.measure === undefined) { bad++; console.log('FAIL ' + id + ' floor a measure of today found ' + String(r.value).replace(/\s+/g, ' ')); continue; }
    rec.values[id] = r.measure; console.log('measured ' + id + ' in ' + Math.round((Date.now() - t0) / 1000) + ' s: ' + String(r.value).replace(/\s+/g, ' ').slice(0, 160));
  }
  fs.mkdirSync(path.dirname(out), { recursive: true }); fs.writeFileSync(out, JSON.stringify(rec, null, 1));
  console.log((bad ? 'FAILED ' + bad : 'PASSED') + ': ' + (ids.length - bad) + ' of ' + ids.length + ' baseline measures written to ' + out);
  return bad ? 1 : 0;
}
if (!level && !opts.only && !failedFrom) { console.error('usage: node run.mjs --level <1|2|3> | --list | --only <id,...> | --failed-from <file>'); process.exit(2); }
if (failedFrom && !failedFrom.ids.length) { console.log('PASSED: nothing failed in ' + opts['failed-from'] + ', so nothing to run again'); process.exit(0); }
if (failedFrom && !opts['lane-worker']) console.log('failed-from: ' + failedFrom.ids.length + ' ids that failed in ' + opts['failed-from'] + (level ? ', level ' + level : '') + ': ' + failedFrom.ids.join(','));

const only = opts.only ? String(opts.only).split(',') : failedFrom ? failedFrom.ids : null;
const chosen = checks.filter((c) => (only ? only.includes(c.id) : forLevel(c)));
if (only) for (const o of only) if (!checks.some((c) => c.id === o)) { console.log('FAIL ' + o + ' floor a check of that id found no such check'); process.exit(1); }
const fxDir = opts.fixture || process.env.CHECKS_FIXTURE || readJson(path.join(HERE, 'config.json'), {}).fixture;
if (fxDir && fs.existsSync(fxDir)) { ctx.fixtureDir = fxDir; ctx.fixtureBefore = hashDir(fxDir); }
const order = [...chosen.filter((c) => c.id !== 'C-035'), ...chosen.filter((c) => c.id === 'C-035')];   // C-035 judges the whole run, so it goes last
let results = [], laneWait = null; const t00 = Date.now();   // laneWait: check-fast, phase Q's wait for lane 1
async function runOne(c, side = false) {
  const t0 = Date.now(); let r;
  const refused = laneRefusal(c.id, side);
  if (refused) r = { value: 'did not run (' + refused + ')', pass: false };
  else {
    try { r = await Promise.race([Promise.resolve(c.run(ctx)), new Promise((_, rej) => setTimeout(() => rej(new CannotRun('timed out after 1900 s')), 1900e3).unref())]); }
    catch (e) { r = { value: e instanceof CannotRun ? 'did not run (' + e.message + ')' : 'did not run (' + (e && e.message ? e.message : e) + ')', pass: false }; }
  }
  return { id: c.id, floor: c.floor, value: r.value, pass: !!r.pass, ms: Date.now() - t0, ...(ACCEPTED.has(c.id) ? { accepted: ACCEPTED.get(c.id).record } : {}) };
}
const failLine = (r) => 'FAIL ' + r.id + ' floor ' + r.floor + ' found ' + String(r.value).replace(/\s+/g, ' ');
const acceptedLine = (r) => { const a = ACCEPTED.get(r.id); return 'ACCEPTED ' + r.id + ' (owner ' + a.record + ', not counted: ' + a.why + ') ' + (r.pass ? 'holds' : 'found ' + String(r.value).replace(/\s+/g, ' ')); };
const report = (r) => { if (ACCEPTED.has(r.id)) console.log(acceptedLine(r)); else if (!r.pass) console.log(failLine(r)); };
if (opts['lane-worker']) process.exit(await laneWorker(String(opts['lane-worker']), String(opts.phase || 'P')));
if (opts.lanes) {
  results = await lanesRun(order.filter((x) => x.kind === 'auto'));
  for (const r of results) report(r);
} else {
  for (const c of order.filter((x) => x.kind === 'auto')) { const r = await runOne(c); results.push(r); report(r); }
}
// person checks: a reminder; with --gate a person check of the level with no passing record fails
const persons = order.filter((x) => x.kind === 'person'), records = [];
try { for (const l of fs.readFileSync(path.join(HERE, 'person.jsonl'), 'utf8').split('\n').filter(Boolean)) records.push(JSON.parse(l)); } catch { /* none yet */ }
let gateFail = 0;
for (const p of persons) {
  const done = records.some((r) => r.check === p.id.replace(/\.b$/, '') && r.pass && (level === null || r.level === level));
  if (opts.gate && !done) { gateFail++; console.log('FAIL ' + p.id + ' floor ' + p.floor + ' found no passing record in checks/person.jsonl'); }
  else console.log('PENDING (by a person) ' + p.id + ' ' + p.title + ' | floor: ' + p.floor + (done ? ' | a passing record exists' : ''));
}
const counted = results.filter((r) => !ACCEPTED.has(r.id)), acc = results.filter((r) => ACCEPTED.has(r.id));
const failed = counted.filter((r) => !r.pass).length + gateFail;
const accText = acc.length ? acc.length + ' accepted by the owner and not counted (' + [...new Set(acc.map((r) => ACCEPTED.get(r.id).record))].join(', ') + '); ' : '';
console.log((failed ? 'FAILED ' + failed : 'PASSED') + ': ' + counted.filter((r) => r.pass).length + ' of ' + counted.length + ' automatic checks hold; ' + accText + persons.length + ' person checks listed (' + Math.round((Date.now() - t00) / 1000) + ' s)');
// the run record
try {
  if (only) throw new Error('a partial run (--only) leaves no record: it would overwrite the last whole level');
  const dir = path.join(HERE, 'runs'); fs.mkdirSync(dir, { recursive: true });
  const git = run('git', ['rev-parse', 'HEAD'], { timeout: 20e3 }).out.trim(), dirty = run('git', ['status', '--porcelain'], { timeout: 30e3 }).out.trim().length > 0;
  const rec = { level, target: ctx.target, at: new Date().toISOString(), commit: git, workTreeClean: !dirty, ...(opts.lanes ? { lanes: Number(opts.lanes) } : {}), ...(laneWait ? { laneWait } : {}), results };
  fs.writeFileSync(path.join(dir, new Date().toISOString().replace(/[:.]/g, '-') + '-level' + (level || 'x') + '.json'), JSON.stringify(rec, null, 1));
  if (level) fs.writeFileSync(path.join(dir, 'last-level' + level + '.json'), JSON.stringify(rec, null, 1));
} catch { /* the record is a help, not a floor */ }
void ROOT; void MON; void rel;
process.exit(failed ? 1 : 0);

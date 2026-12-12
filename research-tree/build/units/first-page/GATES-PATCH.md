# First-page build: the gate changes, ready to apply (helper W1, 2026-12-01)

Not applied. The migration gate refused helper W1's edit of `.claude/hooks/` (GATES-WIRED.md, "Refusals"). Each change
below is an exact Edit (old text, then new text) on the uncommitted hooks of 2026-11-30. **None of it has been run.**
Apply in this order:

1. M-a first. Under today's pattern only an `r5\d-` record opens the hooks to a migration caller, and none covers this
   change. So M-a needs a session the migration gate does not class as a migration caller, or the owner. After M-a, a
   migration caller whose brief has a line `owner: fp1-0013` passes for the rest.
2. U-a to U-g and F-a to F-g. Copy `research-tree/build/units/first-page/rows/*.json` (18 rows) into
   `research-tree/build/rust-plan/` **in the same step as F-d**, not before. Without F-d, the Rust top (b680340f) would be
   asked by its floor gate to start fp-F0, fp-F1a and fp-L.
3. Append the tests. Run `node .claude/hooks/unit-gate.test.mjs`, `node .claude/hooks/floor-gate.test.mjs`,
   `node .claude/hooks/migration-gate.test.mjs` and `node .claude/hooks/selftest.mjs`. Before the change they gave
   15/15, 22/22, 106/0 and 245/0. Expected after: 20/20, 27/27, 113/0 and 245/0.

## M: migration-gate.mjs (item 4)

M-a. Old:
```js
const OWNER_LINE = /^[\s>*#/-]*owner:\s*(r5\d-\d{4})\b/gim, OWNER_CMD = /(?:^|[\s"'#(])owner:\s*(r5\d-\d{4})\b/gim;
```
New:
```js
// Widened 2026-12-01 (helper W1, for fp1-0011):
// owner: fp1-0013
// Any journal id (a series name, a dash, four digits, as tools/journal.mjs writes them). A record still counts only if
// it is found in the journal with status owner, in a day folder of 2026-11-24 or later. Every id that passed before
// still passes; no record passes without status owner.
const OWNER_LINE = /^[\s>*#/-]*owner:\s*([a-z][a-z0-9]{0,7}-\d{4})\b/gim, OWNER_CMD = /(?:^|[\s"'#(])owner:\s*([a-z][a-z0-9]{0,7}-\d{4})\b/gim;
```

Tests (migration-gate.test.mjs). After the line `w('library/journal/2026-11-20/r57.jsonl', rec('r57-9003', 'owner') + '\n');` add:
```js
w('library/journal/2026-12-01/fp1.jsonl', [rec('fp1-9011', 'owner'), rec('fp1-9012', 'reasoned')].join('\n') + '\n');
```
After the line `expect('2 a shell append naming an owner record passes', ...);` add:
```js
expect('2 an owner record of another series (fp1-, status owner) passes', pre('Edit', { file_path: srs, old_string: 'R-001', new_string: 'R-001 changed\nowner: fp1-9011' }), 'allow');
expect('2 a record of another series that is not the owner\'s does not pass', pre('Edit', { file_path: srs, old_string: 'R-001', new_string: 'x\nowner: fp1-9012' }), 'deny', /owner/);
expect('2 an id of another series that is not in the journal does not pass', pre('Edit', { file_path: srs, old_string: 'R-001', new_string: 'x\nowner: fp1-9999' }), 'deny', /owner/);
expect('2 a shell append naming an fp1- owner record passes', bash(`echo x >> ${MIG}/SRS.md # owner: fp1-9011`), 'allow');
expect('4 step 4.3 (build) raised to build-invariant on Opus passes this gate (the unit gate refuses it by its row)', start('build-invariant: Rust fp-F3', `step 4.3. Deliverable: C:/rust-work/units/fp-F3/. ${NAMES} rust-best-practices, wasm-note.`, 'opus'), 'allow');
expect('1 step 4.3 without wasm-note (its skill N) is refused', start('build: Rust fp-F3', `step 4.3. C:/rust-work/units/fp-F3. ${NAMES} rust-best-practices.`), 'deny', /wasm-note/);
expect('1 step 5.0 (the lanes, first page) is a step of PLAN.md', start('build-invariant: Rust fp-L', `step 5.0, ${CK}/run.mjs. ${NAMES}`, 'opus'), 'allow');
```

## U: unit-gate.mjs (items 3 and 5)

U-a (header). Old: `// session_id). Any other session passes untouched. An internal error lets the call through and is logged.`
New: the same line, then:
```js
// The first-page build (2026-12-01, helper W1):
// owner: fp1-0013
// The sessions named on the "Session <first 8 characters>" lines of research-tree/build/FIRST-PAGE-BUILD-STATE.md are
// held too, with their helpers, against the fp- rows only. For them a row whose unit does not start with "fp-" counts as
// no row, so an old Rust row is never theirs to start. The one-helper-a-unit rule counts the helpers of all those
// sessions. A session that RUST-TOP-STATE.md names is held exactly as before.
```
U-b. Old: `const TOP_STATE = resolve(root, 'research-tree', 'build', 'RUST-TOP-STATE.md');` New: the same line, then:
```js
const FP_STATE = resolve(root, 'research-tree', 'build', 'FIRST-PAGE-BUILD-STATE.md');
const FP_PREFIX = 'fp-';
```
U-c. Old:
```js
let top;
try { top = topSession(); } catch (e) { log({ ev: 'error', ...rec, why: 'RUST-TOP-STATE.md: ' + short(e) }); process.exit(0); }
if (!top || !sess.startsWith(top)) process.exit(0);
```
New:
```js
let top = null, fps = [];
try { top = topSession(); } catch (e) { log({ ev: 'error', ...rec, why: 'RUST-TOP-STATE.md: ' + short(e) }); }
const isTop = !!top && sess.startsWith(top);
if (!isTop) { try { fps = sessionsOf(FP_STATE); } catch (e) { log({ ev: 'error', ...rec, why: 'FIRST-PAGE-BUILD-STATE.md: ' + short(e) }); } }
const FP = !isTop && fps.some((s) => sess.startsWith(s));
if (!isTop && !FP) process.exit(0);
```
U-d. Old: `function kit() {` New:
```js
// Every "Session <first 8 characters>" line of a state file, in order (the first-page build's coordinators).
function sessionsOf(p) {
  if (!existsSync(p)) return [];
  return [...readFileSync(p, 'utf8').replace(/^\uFEFF/, '').matchAll(/^Session\s+([0-9a-f]{8})\b/gim)].map((m) => m[1].toLowerCase());
}

function kit() {
```
U-e. Old:
```js
  if (!UNIT_RE.test(unit)) return null;
  const p = join(PLAN_DIR, unit + '.json');
```
New:
```js
  if (!UNIT_RE.test(unit)) return null;
  if (FP && !unit.toLowerCase().startsWith(FP_PREFIX)) return null; // the first-page build holds its fp- rows only
  const p = join(PLAN_DIR, unit + '.json');
```
U-f. Old: `    if (b && BUILD_KINDS.has(k)) {` New:
```js
    if (b && BUILD_KINDS.has(k) && FP && !b.unit.toLowerCase().startsWith(FP_PREFIX)) {
      return `unit gate (U1): "${desc.slice(0, 60)}" names ${b.unit}, which is not a unit of the first-page build; its builders are the fp- rows of research-tree/build/rust-plan/ (FIRST-PAGE-ORCH.md section (c)).`;
    }
    if (b && BUILD_KINDS.has(k)) {
```
U-g. Old: `    const { running: run, tus } = running(d, now);` New:
```js
    const { running: run, tus } = running(d, now);
    if (FP) for (const od of otherSessionDirs(d)) run.push(...running(od, now).running); // one helper a unit over the named sessions
```
and old `// Relative spellings of the Rust workspace in a prompt` becomes:
```js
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

// Relative spellings of the Rust workspace in a prompt
```
Tests to append at the end of unit-gate.test.mjs:
```js
// ---- the first-page build (2026-12-01, helper W1; owner: fp1-0013) ----------------------------------------------------
const FP_ROWS = { ...ROWS,
  'fp-F0': { unit: 'fp-F0', phase: 'B', level: 'fp', kind: 'build-invariant', model: 'opus', needs: [], expected_M: 4.8, limit_M: 7.2, skills: ['R', 'M'] },
  'fp-F3': { unit: 'fp-F3', phase: 'B', level: 'fp', kind: 'build', model: 'sonnet', needs: ['fp-F0'], expected_M: 17.4, limit_M: 26.1, skills: ['R', 'N'] } };
function fpFixture(state = 'Session d6598278\n') {
  const fx = fixture({ session: 'ffffffff', rows: FP_ROWS }); // RUST-TOP-STATE.md names another session
  writeFileSync(join(fx.b, 'FIRST-PAGE-BUILD-STATE.md'), `# First page: the build (state)\n\n${state}`);
  return fx;
}
const f3 = (fx) => [`Deliverable: ${fwd(join(fx.units, 'fp-F3'))}/ (unit fp-F3)`, 'Skills: R, N (rust-best-practices; wasm-note)', 'token limit 26.1 M (expected 17.4 M).'].join('\n');
test('first page: a wrong model is refused, build raised to build-invariant on Opus is refused, the row\'s kind and model pass', () => {
  const fx = fpFixture(); land(fx, 'fp-F0');
  deny(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'opus')), /row says build on sonnet/);
  deny(run(fx, start(fx, 'build-invariant: Rust fp-F3', f3(fx), 'opus')), /row says build on sonnet/);
  allow(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'sonnet')));
});
test('first page: a unit whose needs have not landed is refused; once landed it passes', () => {
  const fx = fpFixture();
  deny(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'sonnet')), /waits: fp-F0 has not landed/);
  land(fx, 'fp-F0');
  allow(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'sonnet')));
});
test('first page: a second helper for one unit is refused, also when the first runs under another named session', () => {
  const fx = fpFixture('Session d6598278\nSession 77778888\n'); land(fx, 'fp-F0');
  helper(fx, 'h1', { desc: 'build: Rust fp-F3' });
  deny(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'sonnet')), /runs already/);
  const fx2 = fpFixture('Session d6598278\nSession 77778888\n'); land(fx2, 'fp-F0');
  const od = join(fx2.proj, '77778888-0000-0000-0000-000000000000', 'subagents'); mkdirSync(od, { recursive: true });
  writeFileSync(join(od, 'agent-h2.meta.json'), JSON.stringify({ description: 'build: Rust fp-F3', toolUseId: 'toolu_h2' }));
  writeFileSync(join(od, 'agent-h2.jsonl'), '{}\n');
  deny(run(fx2, start(fx2, 'build: Rust fp-F3', f3(fx2), 'sonnet')), /runs already/);
});
test('first page: an old Rust row is never this build\'s; the Rust top and another session are as before', () => {
  const fx = fpFixture(); ready(fx);
  deny(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus')), /not a unit of the first-page build/);
  const T = 'ffffffff-0000-0000-0000-000000000000';
  allow(run(fx, { ...start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus'), session_id: T, transcript_path: join(fx.proj, `${T}.jsonl`) }));
  allow(run(fx, { ...start(fx, 'build: Rust fp-F3', 'x', 'opus'), session_id: OTHER }));
});
test('first page: every named session is held; without FIRST-PAGE-BUILD-STATE.md it passes untouched', () => {
  const fx = fpFixture('Session 12345678\nSession d6598278\n');
  deny(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'opus')), /row says/);
  rmSync(join(fx.b, 'FIRST-PAGE-BUILD-STATE.md'));
  allow(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'opus')));
});
```

## F: floor-gate.mjs (item 3)

F-a (header). Before the line `// Cannot see: a hold written without cause (every hold is in the run report), a unit whose row is wrong, a need met` insert:
```js
// The first-page build (2026-12-01, helper W1):
// owner: fp1-0013
// The session on the LAST "Session <first 8 characters>" line of research-tree/build/FIRST-PAGE-BUILD-STATE.md is held
// the same way. That is the coordinator running the waves now; an earlier one has handed over. It is held against the fp-
// rows only, and its Hold lines are read from that file. A unit gate line of any session that file names counts as a
// start. A row with "on_finding": true (a repair, F9) is never demanded. The Rust top never sees the fp- rows.
```
F-b. Old: `const MAX_BLOCKS = 8; // RUST-RUN.md section 4, U5: "at most 8 in a row"` New: the same line, then:
```js
const FP_STATE = resolve(root, 'research-tree', 'build', 'FIRST-PAGE-BUILD-STATE.md');
const FP_PREFIX = 'fp-';
```
F-c. Old:
```js
let top = null;
try {
  if (!existsSync(PLAN)) process.exit(0);
  const m = /^Session ([0-9a-f]{8})\b/im.exec(readFileSync(STATE, 'utf8'));
  top = m ? m[1].toLowerCase() : null;
} catch (e) { log({ sess, ev: 'error', why: 'state file: ' + short(e) }); process.exit(0); }
if (!top || !sess.toLowerCase().startsWith(top)) process.exit(0);
```
New:
```js
let top = null, fps = [];
if (!existsSync(PLAN)) process.exit(0);
try {
  const m = /^Session ([0-9a-f]{8})\b/im.exec(readFileSync(STATE, 'utf8'));
  top = m ? m[1].toLowerCase() : null;
} catch (e) { log({ sess, ev: 'error', why: 'state file: ' + short(e) }); }
const isTop = !!top && sess.toLowerCase().startsWith(top);
if (!isTop) {
  try { if (existsSync(FP_STATE)) fps = [...readFileSync(FP_STATE, 'utf8').matchAll(/^Session\s+([0-9a-f]{8})\b/gim)].map((m) => m[1].toLowerCase()); }
  catch (e) { log({ sess, ev: 'error', why: 'first-page state file: ' + short(e) }); }
}
const FP = !isTop && fps.length > 0 && sess.toLowerCase().startsWith(fps[fps.length - 1]);
if (!isTop && !FP) process.exit(0);
const HOLDS = FP ? FP_STATE : STATE;
```
F-d. Old:
```js
    if (!unit) continue;
    out.push({ unit, needs:
```
New:
```js
    if (!unit) continue;
    if (unit.toLowerCase().startsWith(FP_PREFIX) !== FP) continue; // the Rust top never sees fp- rows; the first-page coordinator sees only them
    if (FP && o.on_finding === true) continue; // a repair (F9) starts on a finding, never on the floor
    out.push({ unit, needs:
```
F-e. Old: `    if (typeof s === 'string' && s && !(s.startsWith(sess) || sess.startsWith(s))) continue;` New:
```js
    if (typeof s === 'string' && s && !(s.startsWith(sess) || sess.startsWith(s)) &&
      !(FP && fps.some((f) => s.toLowerCase().startsWith(f) || f.startsWith(s.toLowerCase())))) continue;
```
F-f. Old (in readHolds): `  try { text = readFileSync(STATE, 'utf8'); } catch { return out; }` New: `  try { text = readFileSync(HOLDS, 'utf8'); } catch { return out; }`

F-g. Old: `in RUST-TOP-STATE.md. Block ${n} of ${MAX_BLOCKS} in a row.` New: `in ${FP ? 'FIRST-PAGE-BUILD-STATE.md' : 'RUST-TOP-STATE.md'}. Block ${n} of ${MAX_BLOCKS} in a row.`

Tests to append at the end of floor-gate.test.mjs:
```js
// ---- the first-page build (2026-12-01, helper W1; owner: fp1-0013) ----------------------------------------------------
const TOP_ELSE = '# state\n\nSession 99990000, kind orchestrate\n';
const FPS = (extra = '') => `# First page: the build (state)\n\nSession 12345678\nSession d6598278\n${extra}`;
function fpFix(o = {}) {
  const f = fixture({ state: TOP_ELSE, ...o });
  writeFileSync(join(f.repo, 'research-tree', 'build', 'FIRST-PAGE-BUILD-STATE.md'), o.fp ?? FPS());
  return f;
}
const fpRow = (unit, needs = [], extra = {}) => row(unit, needs, 'Rust FP cargo', extra);
test('first page: the last named session cannot stop while an fp- unit is ready and a slot free; with none ready it passes', () => {
  const o = stop(fpFix({ rows: [fpRow('fp-F0'), fpRow('fp-F3', ['fp-F0'])] }));
  blocked(o, 'fp-F0'); assert.match(o.reason, /FIRST-PAGE-BUILD-STATE\.md/); assert.doesNotMatch(o.reason, /fp-F3/);
  assert.equal(stop(fpFix({ rows: [fpRow('fp-F0'), fpRow('fp-F3', ['fp-F0'])], landings: [{ unit: 'fp-F0', kind: 'land', exit: 0 }],
    unitLog: [{ ev: 'allow', unit: 'fp-F3', sess: 'd6598278' }] })), null);
});
test('first page: an old Rust row that is ready is never demanded of it, nor an F9 row (on_finding)', () => {
  assert.equal(stop(fpFix({ rows: [row('relay'), fpRow('fp-F9-F3', [], { on_finding: true })] })), null);
});
test('first page: the Rust top never sees the fp- rows; its own ready row still blocks it', () => {
  assert.equal(stop(fpFix({ state: STATE, rows: [fpRow('fp-F0')] })), null);
  blocked(stop(fpFix({ state: STATE, rows: [fpRow('fp-F0'), row('relay')] })), 'relay');
});
test('first page: an earlier named session (handed over) and another session pass', () => {
  assert.equal(stop(fpFix({ rows: [fpRow('fp-F0')], fp: 'Session d6598278\nSession 55556666\n' })), null);
  assert.equal(stop(fpFix({ rows: [fpRow('fp-F0')] }), { sid: OTHER }), null);
});
test('first page: a start logged by an earlier named session counts, another session\'s does not; a Hold in its state file holds', () => {
  assert.equal(stop(fpFix({ rows: [fpRow('fp-F0')], unitLog: [{ ev: 'allow', unit: 'fp-F0', sess: '12345678' }] })), null);
  blocked(stop(fpFix({ rows: [fpRow('fp-F0')], unitLog: [{ ev: 'allow', unit: 'fp-F0', sess: '99990000' }] })), 'fp-F0');
  assert.equal(stop(fpFix({ rows: [fpRow('fp-F0')], fp: FPS('- Hold fp-F0: waits for 1 measurement\n') })), null);
});
```

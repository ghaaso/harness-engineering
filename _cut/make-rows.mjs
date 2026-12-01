// make-rows.mjs (fp-F0, 2026-12-01): writes one row file a unit for the cut of fp-F2 to fp-F5, and prints the table.
// expected_M = the parent's measured figure x this unit's share of the parent's work items (FIRST-PAGE-ORCH.md (a) rows
// and the SKILLS-RUN / IMPECCABLE-RUN build items it carries); limit_M = 1.3 x expected_M. Run: node _cut/make-rows.mjs
import { writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url));
const R = 'docs/program/monitor/round9/rust/';
const RUST = 'cd docs/program/monitor/round9/rust && ';
const ORACLE = 'node docs/program/monitor/round9/migration/checks/first-page-oracle.mjs (fp-F1a) on the fixture with a fixed now';
const PARENT = {
  'fp-F2': { M: 32.3, basis: 'r57-0173 (median Opus builder unit with its helpers)', plan: '4.2' },
  'fp-F3': { M: 17.4, basis: 'RUST-OWNER-REPORT (g), l2-fix-planview-content', plan: '4.3' },
  'fp-F4': { M: 17.4, basis: 'RUST-OWNER-REPORT (g), l2-fix-planview-content', plan: '4.4' },
  'fp-F5': { M: 14.0, basis: 'r57-0173 (the low end of a first builder helper)', plan: '4.5' },
};
const B = ['B', 'FM-02', 'FM-03', 'FM-06'];
// [unit, parent, items, kind, model, needs, skills, srs, fm, files, tests, oracle, target, calls, items carried, note]
const U = [
  ['fp-R1', 'fp-F2', 1, 'build', 'sonnet', ['fp-F0', 'fp-F1a'], ['R', 'M'], ['R-052', 'R-033', 'R-091'], ['FM-11', 'FM-21', 'FM-22', 'FM-23'],
    [R + 'crates/reader/src/app_records.rs', R + 'crates/reader/tests/fp_app_records.rs'],
    [RUST + 'cargo test -p reader --locked --test fp_app_records'],
    'the app records of the fixture equal measure.mjs\'s list (local, cli, lastCli, title, archived, spawnedFrom, summary) for every record; a record that does not parse is counted; the folder is found per user (no profile name in the code). Fails on the skeleton (empty list).',
    'C:/rust-work/target-reader', 40, 'his point 2 (the app\'s records, read part)'],
  ['fp-R2', 'fp-F2', 1.5, 'build-invariant', 'opus', ['fp-F0', 'fp-F1a'], ['R', 'M'], ['R-001', 'R-031', 'R-090'], ['FM-01', 'FM-04', 'FM-11', 'FM-12'],
    [R + 'crates/reader/src/transcript.rs', R + 'crates/reader/src/starter.rs', R + 'crates/reader/tests/fp_starter.rs'],
    [RUST + 'cargo test -p reader --locked --test fp_starter', RUST + 'cargo test -p reader --locked --lib transcript'],
    'every session\'s starter equals build.mjs starterOf (kind, how, both places) on the fixture; the planted cases parent not known (launch names an id with no file) and parent guessed (same title within 60 s, no launch record) give not known. transcript.rs reads via launch, fork, clear and compact with their line. Fails on the skeleton (all not known).',
    'C:/rust-work/target', 50, 'his point 2 (starter from both records), point 10 (no guess)'],
  ['fp-R3', 'fp-F2', 1, 'build', 'sonnet', ['fp-F0', 'fp-F1a'], ['R', 'M'], ['R-001', 'R-007'], ['FM-01', 'FM-04'],
    [R + 'crates/reader/src/takeover.rs', R + 'crates/reader/tests/fp_takeover.rs'],
    [RUST + 'cargo test -p reader --locked --test fp_takeover'],
    'every take-over (from, rule, quote) equals build.mjs section 3 on the fixture. Fails on the skeleton (empty list).',
    'C:/rust-work/target-server', 40, 'take-overs, two named rules (dashed arrows)'],
  ['fp-R4', 'fp-F2', 1.5, 'build-invariant', 'opus', ['fp-F0', 'fp-F1a'], ['R', 'M'], ['R-031', 'R-091', 'R-090'], ['FM-01', 'FM-11', 'FM-12', 'FM-21', 'FM-22'],
    [R + 'crates/reader/src/snapshot.rs', R + 'crates/reader/tests/fp_snapshot.rs'],
    [RUST + 'cargo test -p reader --locked --test fp_snapshot', RUST + 'cargo test -p reader --locked --lib snapshot'],
    'one session per app record, its files joined by cliSessionId and by fork or clear records, equals build.mjs\'s sessions (files) on the fixture; find_parents keeps no guess (the planted parent-guessed case has no parent). Every fact of today but the parent unchanged (FM-01.data). Fails on the skeleton.',
    'C:/rust-work/target-l1-gate-4', 50, 'his point 2 (second files merged), point 10 (the 60 s title guess removed)'],
  ['fp-R5a', 'fp-F2', 1.25, 'build-invariant', 'opus', ['fp-F0', 'fp-F1a'], ['R', 'M'], ['R-092', 'R-027', 'R-090'], ['FM-01', 'FM-04', 'FM-12'],
    [R + 'crates/reader/src/status.rs (times, status_at)', R + 'crates/reader/tests/fp_status.rs'],
    [RUST + 'cargo test -p reader --locked --test fp_status'],
    'the two times (minutes and samples) and every session\'s status now (word, how, rule or place) equal build.mjs section 4 on the fixture; the planted case status not known gives not known. Fails on the skeleton (empty list).',
    'C:/rust-work/target-l1-fix-base-lint', 50, 'his point 3 (five words by named rules)'],
  ['fp-R5b', 'fp-F2', 0.75, 'build-invariant', 'opus', ['fp-R5a'], ['R', 'M'], ['R-028', 'R-092', 'R-090'], ['FM-01', 'FM-04'],
    [R + 'crates/reader/src/status.rs (changes)', R + 'crates/reader/tests/fp_status_changes.rs'],
    [RUST + 'cargo test -p reader --locked --test fp_status_changes', RUST + 'cargo test -p reader --locked --test fp_status'],
    'status_at at three past times of the fixture uses only records dated by then (archive and summary give not known before now); changes() agrees with status_at at every change. Fails on the skeleton.',
    'C:/rust-work/target-l1-fix-base-lint', 40, 'his point 9 (status at a past time)'],
  ['fp-R6a', 'fp-F2', 1.25, 'build-invariant', 'opus', ['fp-R1', 'fp-R2', 'fp-R3', 'fp-R4', 'fp-R5a'], ['R', 'M'], ['R-031', 'R-090', 'R-001'], ['FM-01', 'FM-04', 'FM-21'],
    [R + 'crates/reader/src/convert.rs', R + 'crates/reader/src/model.rs', R + 'crates/reader/tests/fp_convert.rs'],
    [RUST + 'cargo test -p reader --locked --test fp_convert', RUST + 'cargo test -p reader --locked'],
    'Session carries starter and status as truth::Known (parent goes), shown_ids no longer drops a starter not on show; every fact of today but the parent equal (C-031 as changed); FirstPageFacts per session equal the oracle. Fails on the skeleton.',
    'C:/rust-work/target', 50, 'his point 10 on the reader\'s output'],
  ['fp-R6b', 'fp-F2', 0.75, 'build-invariant', 'opus', ['fp-R6a', 'fp-R5b'], ['R', 'M'], ['R-031', 'R-033', 'R-052', 'R-090'], ['FM-01', 'FM-12', 'FM-23'],
    [R + 'crates/reader/src/lib.rs', R + 'crates/reader/src/main.rs', R + 'crates/reader/tests/fp_oracle.rs'],
    [RUST + 'cargo test -p reader --locked --test fp_oracle', RUST + 'cargo test -p reader --locked'],
    'read_all reads the app records (folder from LOCALAPPDATA per user, an argument in main.rs) and gives FirstPageFacts and the status changes; the whole output on the fixture equals ' + ORACLE + ' for starter, take-over and status, with how each is known (the reader half of C-090); 0 bytes of the fixture changed (C-033, C-035).',
    'C:/rust-work/target', 45, 'the reader half of C-090; C-030, C-031, C-035'],
  ['fp-P1', 'fp-F3', 1.5, 'build-invariant', 'opus', ['fp-F0'], ['R', 'N'], ['R-001', 'R-008', 'R-090'], ['FM-01', 'FM-04', 'FM-15', 'FM-24'],
    [R + 'crates/picture/src/layout/boxes.rs', R + 'crates/picture/tests/fp_boxes.rs'],
    [RUST + 'cargo test -p picture --locked --test fp_boxes'],
    'box_level on the oracle\'s facts in the page\'s data shape (fp-F1b) gives build.mjs section 5\'s boxes (root, members, holder, handed, helpers) at the top and one level down; a root whose starter is not known is its own box with no line from him; finished boxes past the limit fold (I4); waits_inside lists the waits (I2). Fails on the skeleton (no boxes).',
    'C:/rust-work/target-A-skel-hooks', 45, 'his point 4 (layers); I2 data, I4'],
  ['fp-P2', 'fp-F3', 2, 'build', 'sonnet', ['fp-F0'], ['R', 'N'], ['R-001', 'R-008', 'R-009', 'R-010'], ['FM-01', 'FM-04', 'FM-15', 'FM-24'],
    [R + 'crates/picture/src/layout/tree/mod.rs (all but draw_clock, draw_band)', R + 'crates/picture/src/layout/tree/rails.rs'],
    [RUST + 'cargo test -p picture --locked --test layout_tree', RUST + 'cargo test -p picture --locked --lib'],
    'FM-01.picture: the remade view-0 sets of l2-sets.json (fp-F1b) for the box tree; boxes as a normal tree (parent above, children below), rows wrap under their parent at narrow widths with no rails and no sideways scroll; a box grows with its name; the state fallback at tree/mod.rs:170 is gone. Lands after fp-P1 and fp-F1b.',
    'C:/rust-work/target-l2-fix-layout', 50, 'his point 1 (normal tree); N15 and I5 (wrap), N10 and N21 (box grows)'],
  ['fp-P3', 'fp-F3', 2, 'build', 'sonnet', ['fp-F0'], ['R', 'N'], ['R-001', 'R-007', 'R-022', 'R-090'], ['FM-01', 'FM-04', 'FM-15', 'FM-24'],
    [R + 'crates/picture/src/layout/cards.rs', R + 'crates/picture/src/layout/lines.rs'],
    [RUST + 'cargo test -p picture --locked --test layout_cards', RUST + 'cargo test -p picture --locked --test layout_lines'],
    'the remade sets of l2-sets.json (fp-F1b): a box carries its root\'s name and its holder\'s word with the word\'s mark, a chevron that opens it in place (I1), and why it is quiet (I6); a started line only for a recorded starter, a took-over line dashed, none for not known (R-007 as approved); the fallback at cards.rs:131 is gone; the pop-up names whose record it quotes (N18). Lands after fp-P1 and fp-F1b.',
    'C:/rust-work/target-A-skel-layout', 50, 'his point 2 (lines seen); I1, I6, N18'],
  ['fp-P4', 'fp-F3', 2, 'build', 'sonnet', ['fp-F0'], ['R', 'N'], ['R-001', 'R-004', 'R-005', 'R-008', 'R-090'], ['FM-01', 'FM-04', 'FM-15', 'FM-24'],
    [R + 'crates/picture/src/layout/mod.rs', R + 'crates/picture/src/layout/wall.rs'],
    [RUST + 'cargo test -p picture --locked --test layout_hooks', RUST + 'cargo test -p picture --locked --test layout_whole'],
    'the remade sets (fp-F1b): view 0 draws the hooks as one block "Hooks, read <time>" with refused and failed counts, each with its mark; R-004 arrows go to the block and R-005 holds; the header has a path back (N11), the count of waits is a path to them (I2) and each source shows how old its reading is, stale past the reader\'s interval (I3); the fallback at mod.rs:172 is gone; the sections are wired in order. Lands after fp-P1, fp-P2, fp-P3 and fp-F1b.',
    'C:/rust-work/target-l2-gate-3', 50, 'hooks block; N11, I2, I3'],
  ['fp-P5', 'fp-F3', 1.5, 'build-invariant', 'opus', ['fp-F0'], ['R', 'N'], ['R-090', 'R-056', 'R-057'], ['FM-01', 'FM-15', 'FM-24', 'FM-29', 'FM-30'],
    [R + 'crates/picture/src/layout/draw.rs', R + 'crates/picture/src/layout/text.rs', R + 'glue/src/statements.rs', R + 'crates/picture/tests/fp_say.rs'],
    [RUST + 'cargo test -p picture --locked --test fp_say', RUST + 'cargo test -p glue --locked', RUST + 'cargo check -p glue --locked --target wasm32-unknown-unknown'],
    'say draws recorded plain, worked out with the one dash (I9) and not known in its own style with the words "not known"; its mark is the weakest under it; the text carries its provenance for a screen reader (I7); statements() gives every said text with its records in the JSON of glue/src/statements.rs; a text with nothing under it is listed with no record. Fails on the skeleton (say draws nothing, statements empty).',
    'C:/rust-work/target-pv-view-2', 45, 'his point 10 on the page (say, statements); I7, I9'],
  ['fp-C1a', 'fp-F4', 1.5, 'build', 'sonnet', ['fp-F0'], ['R', 'N'], ['R-002', 'R-015', 'R-094'], ['FM-01', 'FM-15', 'FM-24'],
    [R + 'crates/picture/src/logic/views.rs'],
    [RUST + 'cargo test -p picture --locked --lib logic::views'],
    'views.rs oracle cases (crates/picture/src/logic/oracle/views.json, remade by fp-F1b): one switch (All sessions, Hooks), one step "Narrower to Hooks", boxes open One session and Its files; a step that cannot be taken returns a visible reason, never AskPick alone (his point 8, R-094); the chevron opens a box in place, a click on the box opens One session (I1). Lands after fp-F1b.',
    'C:/rust-work/target-fence', 45, 'his points 7 and 8; I1 (click half)'],
  ['fp-C1b', 'fp-F4', 2, 'build', 'sonnet', ['fp-F0'], ['N', 'P'], ['R-002', 'R-009', 'R-056', 'R-057', 'R-092'], ['FM-19', 'FM-20', 'FM-33'],
    [R + 'app/src-tauri/front/index.html'],
    ['node docs/program/monitor/round9/migration/checks/run.mjs --level 2 --only C-002,C-005,C-024'],
    'the header holds the switch, "Narrower to Hooks" (N2) and the hint as native buttons (N14); one type scale and 16 px pop-up body (N6, N9); lang, viewport, an h1, aria-hidden on decorative shapes, times in the machine\'s time zone by Intl.DateTimeFormat (SKILLS-RUN section 3); D.stateAt passes the reader\'s status and starter (truth::Known JSON) instead of ENDED_FOR. Lands after fp-F1b and fp-R6b.',
    'C:/rust-work/target-inst', 45, 'his point 7 (controls), N2, N6, N9, N14, SKILLS-RUN section 3; point 3 on the page'],
  ['fp-C2', 'fp-F4', 2.5, 'build', 'sonnet', ['fp-F0'], ['R', 'N'], ['R-093', 'R-009', 'R-041'], ['FM-15', 'FM-29', 'FM-30'],
    [R + 'crates/picture/src/logic/camera.rs', R + 'glue/js/glue.js'],
    [RUST + 'cargo test -p picture --locked --lib logic::camera', 'node docs/program/monitor/round9/migration/checks/run.mjs --level 2 --only C-091,C-094'],
    'camera.rs oracle cases (logic/oracle/camera.json, remade by fp-F1b): the thing he acted on, or else the first box in view, keeps its place (scroll anchoring); glue.js no longer sets scrollTop = 0 (glue.js:131); the view, the opened box and his place are in the address (N13); detail opens on click and focus (N5); every box gets a focusable element with role button and a name (N14); at 800 x 600 and 600 px wide "You", the first waiting box and the count are reached with no sideways scroll (N15). Lands after fp-F1b.',
    'C:/rust-work/target-A-lanes', 50, 'his point 6; N5, N13, N14, N15'],
  ['fp-C3', 'fp-F4', 2, 'build', 'sonnet', ['fp-F0'], ['R', 'N', 'P'], ['R-013', 'R-041', 'R-093'], ['FM-15', 'FM-26', 'FM-33', 'FM-34'],
    [R + 'crates/picture/src/logic/page.rs', R + 'crates/server/src/settings.rs', R + 'glue/src/lib.rs'],
    [RUST + 'cargo test -p picture --locked --lib logic::page', RUST + 'cargo test -p server --locked', 'node docs/program/monitor/round9/migration/checks/run.mjs --level 2 --only C-013,C-092,C-095'],
    'a press on a box moves it and its lines follow; a press on empty space draws the range box (R-013 as approved); a moved box keeps its place across a refresh, a view change and a restart (settings.rs, FM-33); a focused box moves with the arrow keys (N12); keys step through what waits (I8); the start state comes from the address (N13). Lands after fp-F1b.',
    'C:/rust-work/target-l3-gate-3', 50, 'his point 5; N12, N13 (page half), I8'],
  ['fp-H1a', 'fp-F5', 1, 'build', 'sonnet', ['fp-P2'], ['R', 'N'], ['R-028', 'R-009'], ['FM-01', 'FM-15', 'FM-24'],
    [R + 'crates/picture/src/layout/tree/mod.rs (draw_band)'],
    [RUST + 'cargo test -p picture --locked --test layout_tree'],
    'the remade History sets (fp-F1b): History draws the same boxes and levels as Now, larger. Lands after fp-F1b.',
    'C:/rust-work/target-l2-fix-layout', 40, 'his point 9 (same boxes, larger)'],
  ['fp-H1b', 'fp-F5', 0.75, 'build', 'sonnet', ['fp-H1a'], ['R', 'N'], ['R-028'], ['FM-01', 'FM-15'],
    [R + 'crates/picture/src/layout/tree/mod.rs (draw_clock)'],
    [RUST + 'cargo test -p picture --locked --test layout_tree', 'node docs/program/monitor/round9/migration/checks/run.mjs --level 2 --only C-014'],
    'the remade History sets: the clock and its margin, labels with 0 overlaps, a click in the margin plays back from that time (R-028).',
    'C:/rust-work/target-l2-fix-layout', 35, 'his point 9 (the clock)'],
  ['fp-H2a', 'fp-F5', 0.75, 'build-invariant', 'opus', ['fp-F0'], ['R', 'N'], ['R-028', 'R-090'], ['FM-01', 'FM-04'],
    [R + 'crates/picture/src/logic/query.rs'],
    [RUST + 'cargo test -p picture --locked --lib logic::query'],
    'query.rs oracle cases (logic/oracle/query.json, remade by fp-F1b): overlay takes truth::Known<Status> and writes no "quiet" or "ended" of its own; a minute with no record dated by then shows not known (C-090 on History). Fails on the skeleton\'s not-sent status.',
    'C:/rust-work/target-l3-triage', 40, 'his point 9 and point 10 (status at a past time)'],
  ['fp-H2b', 'fp-F5', 0.5, 'build', 'sonnet', ['fp-F0'], ['R', 'N'], ['R-028'], ['FM-01', 'FM-04'],
    [R + 'crates/picture/src/logic/clock.rs'],
    [RUST + 'cargo test -p picture --locked --lib logic::clock'],
    'clock.rs oracle cases (logic/oracle/clock.json, remade by fp-F1b): set_page and play_from pick, for each session, the status change in force at the minute played. Lands after fp-F1b.',
    'C:/rust-work/target-win', 35, 'his point 9 (playback)'],
];
const sum = {}; const items = {};
for (const u of U) items[u[1]] = (items[u[1]] || 0) + u[2];
const round = x => Math.round(x * 100) / 100;
const rows = [];
for (const [unit, parent, n, kind, model, needs, skills, srs, fm, files, tests, oracle, target, calls, carries] of U) {
  const p = PARENT[parent]; const expected = round(p.M * n / items[parent]);
  const row = { unit, phase: 'B', level: 'fp', kind, model, needs, expected_M: expected, limit_M: round(1.3 * expected),
    basis: `computed: ${parent}'s measured ${p.M} M (${p.basis}) x ${n} of its ${items[parent]} work items (fp-F0 _cut/README.md)`,
    calls, skills, plan_rows: [p.plan], srs_rows: srs, fm_rows: [...B, ...fm], files, tests, oracle,
    lane: 'Rust FP cargo', target, cargo_jobs: 4, carries, parent, copy: 'C:/rust-work/units/' + unit };
  writeFileSync(join(HERE, unit + '.json'), JSON.stringify(row, null, 1) + '\n');
  sum[parent] = round((sum[parent] || 0) + expected); rows.push(row);
}
for (const r of rows) console.log([r.unit, r.parent, r.kind, r.model, r.expected_M, r.limit_M, r.needs.join(' '), r.target.replace('C:/rust-work/', '')].join(' | '));
for (const k of Object.keys(sum)) console.log(k, 'parent', PARENT[k].M, 'sum of units', sum[k], 'items', items[k]);

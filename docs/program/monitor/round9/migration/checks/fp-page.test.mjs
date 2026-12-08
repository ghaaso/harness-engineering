// Tests of the first page's new page checks (fp-page.mjs, fp-B4). Plain Node: node --test fp-page.test.mjs
// FM-01.breakit: each judge is run on the measured state of a page that holds its floor (it passes), on the state today's
// tool gives (it jumps to the top, has no drag of boxes, and a Narrower that only outlines: it fails), and on a page with one
// fault planted (it fails). The run of each check on today's tool itself is `run.mjs --target today --only <id>`.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { HERE } from './lib.mjs';
import { judgePlace, judgeDrag, judgeNarrower, judgeReach, judgeKeys, judgeSteps, STEPS, DRAG, FP_PAGE, FP_CHECKS } from './fp-page.mjs';

const box = (k, x, y, inView = true) => ({ k, r: [x, y, x + 120, y + 40], inView });
const lookAt = (top, dy, ks = ['s:BR1', 's:UX', 'h:hooks']) => ({ top, boxes: ks.map((k, i) => box(k, 100 + i * 200, 300 + i * 10 + dy)) });

test('C-091: the box in view keeps its place across Hooks and back; today jumps to the top', () => {
  const good = { start: lookAt(400, 0), mid: lookAt(380, 0), end: lookAt(400, 0), other: 'Hooks', from: 'All sessions', size: '800 x 600' };
  assert.equal(judgePlace(good).pass, true, judgePlace(good).value);
  const today = { ...good, mid: lookAt(0, 400), end: lookAt(0, 400) };                       // glue.js: scrollTop = 0 on a jump
  assert.equal(judgePlace(today).pass, false);
  const back = { ...good, end: lookAt(0, 2) };                                                   // planted: kept going, 2 px off back
  assert.match(judgePlace(back).value, /coming back/); assert.equal(judgePlace(back).pass, false);
  const flat = { ...good, start: lookAt(0, 0) };                                                 // planted: never scrolled
  assert.match(judgePlace(flat).value, /not scrolled/);
  assert.equal(judgePlace({ why: 'no view scrolls' }).pass, false);
  const gone = { ...good, mid: { top: 0, boxes: [] } };                                          // planted: every box gone in Hooks
  assert.equal(judgePlace(gone).pass, false);
  const err = { ...good, errors: 'TypeError' }; assert.equal(judgePlace(err).pass, false);
});

const dragged = () => ({ key: 's:BR1', viewBefore: '0|', viewAfter: '0|', place0: [-200, -10], moved: [-200 + DRAG[0], -10 + DRAG[1]], boxRect: [300, 300, 420, 340],
  lines: [{ from: 'you', to: 's:BR1', ends: [[50, 40], [360, 300.5]] }], afterRefresh: [-116, 36], afterView: [-116.4, 36.2], afterRestart: [-116, 36] });
test('C-092: a dragged box moves, its lines follow, and it stays after a refresh, a change of view and a restart', () => {
  assert.equal(judgeDrag(dragged()).pass, true, judgeDrag(dragged()).value);
  const today = { ...dragged(), viewAfter: '2|BR1', moved: [-200, -10] };                        // today: the press opens BR1
  assert.equal(judgeDrag(today).pass, false);
  const range = { ...dragged(), moved: [-200, -10] };                                             // planted: a range box, nothing moved
  assert.match(judgeDrag(range).value, /moved by 0,0/);
  for (const k of ['afterRefresh', 'afterView', 'afterRestart']) {                                 // planted: lost at each of the three
    const m = { ...dragged(), [k]: [-200, -10] }; assert.equal(judgeDrag(m).pass, false, k);
    const n = { ...dragged(), [k]: null }; assert.equal(judgeDrag(n).pass, false, k + ' gone');
  }
  const loose = { ...dragged(), lines: [{ from: 'you', to: 's:BR1', ends: [[50, 40], [360 - DRAG[0], 300 - DRAG[1]]] }] };   // the line stayed behind
  assert.match(judgeDrag(loose).value, /ends .* px from s:BR1/);
  assert.equal(judgeDrag({ ...dragged(), lines: [] }).pass, false);
  assert.equal(judgeDrag({ why: 'no session box' }).pass, false);
});

const pressRow = (label, before, after, o = {}) => ({ label, control: { disabled: false, desc: '', ...(o.control || {}) }, before, after, reasonsBefore: o.rb || [], reasonsAfter: o.ra || [] });
test('C-093: every press of Narrower changes the page or says why; an outline only fails', () => {
  const good = [pressRow('All sessions', '0|', '1|'), pressRow('Hooks', '1|', '1|', { ra: ['Open a box first: One session opens from a box'] }),
    pressRow('Its files BR1', '3|BR1', '3|BR1', { control: { disabled: true, desc: 'Its files is the narrowest view' } }), { label: 'History', control: null }];
  assert.equal(judgeNarrower(good).pass, true, judgeNarrower(good).value);
  const today = [pressRow('All sessions', '0|', '1|'), pressRow('Hooks', '1|', '1|', { ra: ['Click a session on the picture to open it.'] }),
    pressRow('Its files BR1', '3|BR1', '3|BR1', { control: { disabled: true } })];                // today: disabled at view 3, no reason
  assert.equal(judgeNarrower(today).pass, false); assert.match(judgeNarrower(today).value, /Its files BR1: pressed \(disabled\)/);
  const outline = [pressRow('Hooks', '1|', '1|')];                                                // the outline only (AskPick, 1,800 ms)
  assert.equal(judgeNarrower(outline).pass, false);
  const stale = [pressRow('Hooks', '1|', '1|', { rb: ['an old notice'], ra: ['an old notice'] })];   // planted: a notice that was there already
  assert.equal(judgeNarrower(stale).pass, false);
  assert.equal(judgeNarrower([]).pass, false);
});

const reached = (text = '') => ({ found: true, ok: true, r: [10, 10, 100, 30], scrolledSideways: 0, text });
const reachRow = (size, o = {}) => ({ size, you: reached('You'), wait: reached('UX waits for you'), count: reached('4 sessions wait for you'), sideways: 0, ...o });
test('C-094: at 800 x 600 and 600 x 800 the three are reached with no sideways scroll', () => {
  const good = [reachRow('800 x 600'), reachRow('600 x 800')];
  assert.equal(judgeReach(good).pass, true, judgeReach(good).value);
  const today = [reachRow('800 x 600', { count: { found: false }, wait: { found: false } }), reachRow('600 x 800', { count: { found: false } })];   // today names the waits, no count
  assert.equal(judgeReach(today).pass, false);
  assert.equal(judgeReach([reachRow('800 x 600'), reachRow('600 x 800', { sideways: 140 })]).pass, false);              // planted: sideways scroll
  assert.equal(judgeReach([reachRow('800 x 600'), reachRow('600 x 800', { you: { ...reached(), ok: false } })]).pass, false);   // You out of view
  assert.equal(judgeReach([reachRow('800 x 600', { wait: { ...reached(), scrolledSideways: 60 } })]).pass, false);        // reached only sideways
  assert.equal(judgeReach([]).pass, false);
});

const keysGood = () => ({ views: [{ label: 'All sessions', boxes: ['box:s:BR1', 'box:s:UX'], controls: ['ctl:All sessions', 'ctl:Hooks'], seen: ['ctl:All sessions', 'ctl:Hooks', 'box:s:BR1', 'box:s:UX'], presses: 4 }],
  arrows: { key: 's:BR1', focused: true, place0: [0, 0], moved: [24, 16], back: [0, 0.4], viewBefore: '0|', viewAfter: '0|' } });
test('C-095: every box and control is reached with Tab, and a focused box moves with the arrows', () => {
  assert.equal(judgeKeys(keysGood()).pass, true, judgeKeys(keysGood()).value);
  const today = { views: [{ ...keysGood().views[0], seen: ['ctl:All sessions', 'ctl:Hooks'] }], arrows: { key: 's:BR1', focused: false } };   // today: SVG boxes take no focus
  assert.equal(judgeKeys(today).pass, false); assert.match(judgeKeys(today).value, /2 not reached with Tab/);
  const still = keysGood(); still.arrows.moved = [0, 0]; assert.equal(judgeKeys(still).pass, false);        // planted: arrows move the clock, not the box
  const opened = keysGood(); opened.arrows.viewAfter = '2|BR1'; assert.equal(judgeKeys(opened).pass, false);
  const stuck = keysGood(); stuck.arrows.back = [24, 16]; assert.equal(judgeKeys(stuck).pass, false);
  const ctl = keysGood(); ctl.views[0].seen = ctl.views[0].seen.filter((k) => k !== 'ctl:Hooks'); assert.equal(judgeKeys(ctl).pass, false);
  const empty = keysGood(); empty.views[0].boxes = []; assert.equal(judgeKeys(empty).pass, false);
});

const stepsGood = () => STEPS.map((s) => ({ n: s.n, got: s.want, said: s.reason ? ['Open a box first'] : [], control: { disabled: false, desc: '' }, pressed: s.pressed || null,
  layerBefore: { at: 1, of: 3 }, layerAfter: { at: s.layer === 'more' ? 2 : 1, of: 3 } }));
test('C-002 rewritten: the layer steps on Now, then the views from a session and the switch', () => {
  const stuck = stepsGood(); stuck[0] = { ...stuck[0], layerAfter: { at: 1, of: 3 } }; assert.equal(judgeSteps(stuck).pass, false);   // planted: + changes no layer
  const views = stepsGood(); views[0] = { ...views[0], got: '1|' }; assert.equal(judgeSteps(views).pass, false);                       // planted: + opens Hooks (the old rule)
  const blind = stepsGood(); delete blind[2].layerAfter; assert.equal(judgeSteps(blind).pass, false);                                   // planted: no layer given
  assert.equal(STEPS.length, 12);
  assert.equal(judgeSteps(stepsGood()).pass, true, judgeSteps(stepsGood()).value);
  const today = stepsGood(); today[9] = { ...today[9], said: [], control: { disabled: true, desc: '' } };      // today: Narrower disabled at view 3
  for (const r of today) if (r.pressed) r.pressed = null;                                                     // today: no aria-pressed on the switch
  assert.equal(judgeSteps(today).pass, false); assert.match(judgeSteps(today).value, /^\d+ of 12/);
  const picks = stepsGood(); picks[0] = { ...picks[0], got: '2|BR1' }; assert.equal(judgeSteps(picks).pass, false);   // planted: a step picks a session
  const keeps = stepsGood(); keeps[6] = { ...keeps[6], got: '2|UX' }; assert.equal(judgeSteps(keeps).pass, false);    // planted: Hooks keeps UX open
  const mute = stepsGood(); mute[1] = { ...mute[1], said: [] }; assert.equal(judgeSteps(mute).pass, false);          // planted: no reason
  const gone = stepsGood(); gone[2] = { ...gone[2], missing: 'no "Hooks" control on show' }; assert.equal(judgeSteps(gone).pass, false);
  assert.equal(judgeSteps(stepsGood().slice(1)).pass, false);                                                 // a step that did not run
});

test('run.mjs registers C-002, C-090 and C-091 to C-095, and drops no id (FM-02)', () => {
  const r = spawnSync(process.execPath, [path.join(HERE, 'run.mjs'), '--list'], { encoding: 'utf8', timeout: 60e3 });
  const ids = r.stdout.split('\n').filter(Boolean).map((l) => l.split(/\s+/)[0]);
  for (const id of ['C-001', 'C-002', 'C-003', 'C-004', 'C-013', 'C-015', 'C-016', 'C-090', 'C-091', 'C-092', 'C-093', 'C-094', 'C-095']) assert.ok(ids.includes(id), id + ' listed');
  assert.deepEqual(Object.keys(FP_PAGE).sort(), ['C-002', ...FP_CHECKS.map((c) => c.id)].sort());
});

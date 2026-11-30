// Oracle tests of unit pv-checks (pv-plan.mjs, the plan view's checks C-081 to C-086; owner: r58-0039).
// The expected values are written out by hand from his words (research-tree/build/briefs/PLANVIEW-POC-2.md: the shape from the
// data, folding never lies, the plan as defined against what happened, a step up close); none comes from the code under test.
// Each check must fail on today's tool (it has no plan view) and on a planted lie, and pass on a true view.
// Run: node --test docs/program/monitor/round9/migration/checks/pv-plan.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { TOOL } from './lib.mjs';
import { shapeOf, shapeLies, foldLies, summaryLies, levelLies, planOfTranscript, planLies, stepLies, judge, checks, PV_IDS } from './pv-plan.mjs';

// ---- the parts of one session: part A (steps a1, a2) and part B (step b1); a2's work feeds b1 (a link leaving A)
const partData = () => ({
  nodes: [{ key: 'A', parent: null, status: 'open' }, { key: 'a1', parent: 'A', status: 'done' }, { key: 'a2', parent: 'A', status: 'open' },
    { key: 'B', parent: null, status: 'notReached' }, { key: 'b1', parent: 'B', status: 'notReached' }],
  links: [{ from: 'a1', to: 'a2', kind: 'plan' }, { from: 'a2', to: 'b1', kind: 'feeds' }, { from: 'A', to: 'B', kind: 'plan' }],
});
const trueFolded = () => ({
  level: 'session', path: ['S1'], form: 'tree', data: partData(),
  boxes: [{ key: 'A', status: 'open', folded: true, hides: ['a1', 'a2'] }, { key: 'B', status: 'notReached', folded: false, hides: [] }, { key: 'b1', status: 'notReached' }],
  links: [{ from: 'A', to: 'B', kind: 'plan' }, { from: 'A', to: 'b1', kind: 'feeds' }],
});

test('shape: a tree, a DAG and a graph are measured from the links, written out by hand', () => {
  const nodes = ['s', 'x', 'y', 'z'].map((key) => ({ key }));
  assert.deepEqual(shapeOf({ nodes, links: [{ from: 's', to: 'x' }, { from: 's', to: 'y' }, { from: 'y', to: 'z' }] }), { form: 'tree', nodes: 4, multiParent: 0, cycles: 0 });
  assert.deepEqual(shapeOf({ nodes, links: [{ from: 's', to: 'x' }, { from: 's', to: 'y' }, { from: 'x', to: 'z' }, { from: 'y', to: 'z' }] }), { form: 'dag', nodes: 4, multiParent: 1, cycles: 0 });
  // work went back: z returned to x; two links of different kinds between the same pair count one parent
  const g = shapeOf({ nodes, links: [{ from: 's', to: 'x', kind: 'plan' }, { from: 's', to: 'x', kind: 'time' }, { from: 'x', to: 'z' }, { from: 'z', to: 'x', kind: 'time' }] });
  assert.equal(g.form, 'graph'); assert.equal(g.cycles, 1); assert.equal(g.multiParent, 1);
  assert.equal(shapeOf({ nodes: [{ key: 'q' }], links: [{ from: 'q', to: 'q' }] }).form, 'graph');
});

test('shape lies: a tree drawn over a DAG, a link drawn that the data lacks, a node neither drawn nor folded', () => {
  assert.deepEqual(shapeLies(trueFolded()), []);
  const v1 = trueFolded(); v1.data.links.push({ from: 'a1', to: 'b1', kind: 'feeds' });                // b1 now has two parents
  assert.match(shapeLies(v1).join('\n'), /form drawn tree, measured dag/);
  const v2 = trueFolded(); v2.links.push({ from: 'B', to: 'A', kind: 'time' });
  assert.match(shapeLies(v2).join('\n'), /B -> A \(time\) drawn, not in the data/);
  const v3 = trueFolded(); v3.boxes = v3.boxes.filter((b) => b.key !== 'b1');
  assert.match(shapeLies(v3).join('\n'), /b1 neither drawn nor folded/);
});

test('folding: the planted lie (a folded box hiding a leaving link) is found; the link drawn to its edge passes', () => {
  assert.deepEqual(foldLies(trueFolded()), []);
  const lie = trueFolded(); lie.links = lie.links.filter((l) => l.kind !== 'feeds');
  assert.deepEqual(foldLies(lie), ['a2 -> b1 (feeds) hidden: A is folded and the link is not drawn to its edge']);
  // a link inside one folded box is not owed
  const inner = trueFolded(); inner.data.links = inner.data.links.filter((l) => l.kind !== 'feeds');
  inner.links = inner.links.filter((l) => l.kind !== 'feeds');
  assert.deepEqual(foldLies(inner), []);
});

test('summaries: the planted lie (done over an unfinished child) is found; done over done children passes', () => {
  assert.deepEqual(summaryLies(trueFolded()), []);
  const lie = trueFolded(); lie.boxes[0].status = 'done';
  assert.deepEqual(summaryLies(lie), ['A says done over a2 (open)']);
  const ok = trueFolded(); ok.boxes[0].status = 'done'; ok.data.nodes[2].status = 'doneOnly';   // ticked without a start is still done
  assert.deepEqual(summaryLies(ok), []);
  const deep = trueFolded(); deep.data.nodes.push({ key: 'a2x', parent: 'a2', status: 'dropped' }); deep.data.nodes[2].status = 'done'; deep.boxes[0].status = 'done';
  assert.deepEqual(summaryLies(deep), ['A says done over a2x (dropped)']);
});

test('one level at a time: only the children of the opened box, and a path back', () => {
  const v = { level: 'part', path: ['S1', 'A'], data: { nodes: [{ key: 'a1', parent: 'A' }, { key: 'a2', parent: 'A' }, { key: 'B', parent: null, outside: true }], links: [] },
    boxes: [{ key: 'a1' }, { key: 'a2' }, { key: 'B', stub: true }], links: [] };
  assert.deepEqual(levelLies(v), []);
  const all = { ...v, boxes: [...v.boxes, { key: 'b1' }] };
  assert.deepEqual(levelLies(all), ['b1 is shown but is not a child of A']);
  assert.deepEqual(levelLies({ ...v, path: [] }), ['no path back: the path is empty below the group view']);
});

// ---- a transcript: four plan calls and the work between them
const T0 = Date.UTC(2026, 10, 30, 10, 0, 0), at = (m) => new Date(T0 + m * 60e3).toISOString();
const call = (m, name, input) => JSON.stringify({ type: 'assistant', timestamp: at(m), message: { content: [{ type: 'tool_use', name, input }] } });
const plan = (m, items) => call(m, 'mcp__ccd_turn__update_plan', { items: items.map(([content, status]) => ({ content, status })) });
const lines = [
  call(0, 'Read', { file_path: 'x' }),                                                          // before any step: work the plan never named
  plan(1, [['Read', 'in_progress'], ['Build', 'pending'], ['Check', 'pending'], ['Tidy', 'pending']]),
  call(2, 'Edit', { file_path: 'C:/w/a.rs' }), call(3, 'Bash', { command: 'cargo check' }),
  plan(4, [['Read', 'pending'], ['Build', 'in_progress'], ['Check', 'pending'], ['Tidy', 'pending']]),                // Read put back
  call(5, 'Write', { file_path: 'C:/w/b.rs' }), call(6, 'Agent', { description: 'helper one', prompt: 'p' }),
  plan(7, [['Read', 'in_progress'], ['Build', 'completed'], ['Check', 'completed'], ['Tidy', 'pending']]),   // back to Read; Check ticked without a start
  call(8, 'Bash', { command: 'node --test' }),
  plan(9, [['Read', 'in_progress'], ['Build', 'completed'], ['Check', 'completed'], ['Ship', 'pending']]),   // Tidy dropped, Ship added
].join('\n');

test('the plan as defined against what happened, from the transcript, written out by hand', () => {
  const p = planOfTranscript(lines, { live: false });
  assert.deepEqual(p.steps.map((s) => [s.key, s.status]), [['Read', 'open'], ['Build', 'done'], ['Check', 'doneOnly'], ['Tidy', 'dropped'], ['Ship', 'notReached']]);
  // within one plan call, ticks come before starts: Build and Check finished, then Read was gone back to
  assert.deepEqual(p.timeEdges, [{ a: 'Read', b: 'Build', back: false }, { a: 'Build', b: 'Check', back: false }, { a: 'Check', b: 'Read', back: true }]);
  assert.deepEqual([...p.planPairs].sort(), ['Build>Check', 'Check>Ship', 'Check>Tidy', 'Read>Build']);
  assert.deepEqual(p.lastPairs, ['Read>Build', 'Build>Check', 'Check>Ship']);
  assert.equal(p.extras, 1);
  const read = p.steps[0];
  assert.deepEqual(read.files, [{ path: 'C:/w/a.rs', how: 'edit' }]); assert.deepEqual(read.commands, ['cargo check', 'node --test']);
  assert.equal(read.ms, 3 * 60e3 + 2 * 60e3);                                                    // 1-4 and 7-9 (the end of the transcript)
  const build = p.steps[1];
  assert.deepEqual(build.files, [{ path: 'C:/w/b.rs', how: 'write' }]); assert.deepEqual(build.helpers, ['helper one']);
  assert.equal(planOfTranscript(lines, { live: true }).steps[4].status, 'next');
  assert.equal(planOfTranscript(lines, { live: true }).steps[0].status, 'now');
});

test('the short forms of the plan tool: advance, done by number and start by number (counted from 1 in the list)', () => {
  const short = [
    plan(1, [['One', 'in_progress'], ['Two', 'pending'], ['Three', 'pending'], ['Four', 'pending'], ['Five', 'pending']]),
    call(2, 'mcp__ccd_turn__update_plan', { advance: true }),                                   // One done, Two starts
    call(3, 'mcp__ccd_turn__update_plan', { done: [2, 3], start: 5 }),                          // Two done, Three ticked, Five starts
  ].join('\n');
  const p = planOfTranscript(short, { live: false });
  assert.deepEqual(p.steps.map((s) => [s.key, s.status]), [['One', 'done'], ['Two', 'done'], ['Three', 'doneOnly'], ['Four', 'notReached'], ['Five', 'open']]);
  assert.deepEqual(p.timeEdges.map((e) => e.a + '>' + e.b), ['One>Two', 'Two>Three', 'Three>Five']);
});

test('a done step whose text comes back unfinished is a new step of the same text; a step started again by number is a return', () => {
  const again = [
    plan(1, [['Land', 'in_progress'], ['Test', 'pending']]),
    plan(2, [['Land', 'completed'], ['Test', 'in_progress']]),
    plan(3, [['Land', 'completed'], ['Test', 'completed'], ['Land', 'pending']]),                // the plan names Land again
    call(4, 'mcp__ccd_turn__update_plan', { start: 2 }),                                       // Test, done, is started again
  ].join('\n');
  const p = planOfTranscript(again, { live: false });
  assert.deepEqual(p.steps.map((s) => [s.key, s.text, s.status]), [['Land', 'Land', 'done'], ['Test', 'Test', 'open'], ['Land#2', 'Land', 'notReached']]);
  assert.deepEqual(p.timeEdges, [{ a: 'Land', b: 'Test', back: false }]);                     // Test started twice in a row: one node
  // the view's two steps named Land pair with the transcript's two in order
  const view = { steps: [{ key: 'L1', names: ['Land'], status: 'done' }, { key: 'T', names: ['Test'], status: 'open' }, { key: 'L2', names: ['Land'], status: 'notReached' }],
    links: [{ from: 'L1', to: 'T', kind: 'plan' }, { from: 'T', to: 'L2', kind: 'plan' }, { from: 'L1', to: 'T', kind: 'time' }], extras: 0 };
  assert.deepEqual(planLies(view, p), []);
  view.steps[2].status = 'done';
  assert.deepEqual(planLies(view, p), ['L2: drawn done, happened notReached']);
});

const sessionView = () => {
  // written by hand from the transcript above: the true view of session S1
  const steps = [['Read', 'open'], ['Build', 'done'], ['Check', 'doneOnly'], ['Tidy', 'dropped'], ['Ship', 'notReached']];
  const links = [['Read', 'Build', 'plan'], ['Build', 'Check', 'plan'], ['Check', 'Ship', 'plan'], ['Check', 'Tidy', 'plan'],
    ['Read', 'Build', 'time'], ['Build', 'Check', 'time'], ['Check', 'Read', 'time']].map(([from, to, kind]) => ({ from, to, kind }));
  return { level: 'session', path: ['S1'], form: 'graph', session: 'S1', extras: 1,
    data: { nodes: steps.map(([key, status]) => ({ key, parent: null, status })), links: structuredClone(links) },
    steps: steps.map(([key, status]) => ({ key, names: [key], status })),
    boxes: steps.map(([key, status]) => ({ key, status })), links };
};

test('plan lies: a status changed, time order merged into the plan line, extras hidden, a step missing', () => {
  const truth = planOfTranscript(lines, { live: false });
  assert.deepEqual(planLies(sessionView(), truth), []);
  const st = sessionView(); st.steps[2].status = 'done';
  assert.deepEqual(planLies(st, truth), ['Check: drawn done, happened doneOnly']);
  const merged = sessionView(); merged.links = merged.links.filter((l) => l.kind !== 'time');
  assert.match(planLies(merged, truth).join('\n'), /Check -> Read \(time\) not drawn/);
  const ex = sessionView(); ex.extras = 0;
  assert.deepEqual(planLies(ex, truth), ['1 calls outside every step, 0 drawn as extras']);
  const gone = sessionView(); gone.steps = gone.steps.filter((s) => s.key !== 'Tidy');
  assert.match(planLies(gone, truth).join('\n'), /Tidy: not drawn/);
  const wrong = sessionView(); wrong.links.push({ from: 'Ship', to: 'Read', kind: 'plan' });
  assert.match(planLies(wrong, truth).join('\n'), /Ship -> Read \(plan\) is not in any written list/);
  const renamed = sessionView(); renamed.steps[3] = { key: 'Ship', names: ['Tidy', 'Ship'], status: 'notReached' }; renamed.steps.pop();
  assert.deepEqual(planLies(renamed, truth), []);                                                // a reader that joins a rename may draw one step
});

test('a step up close: every file, command and helper, the time within a second', () => {
  const truth = planOfTranscript(lines, { live: false });
  const good = { level: 'step', path: ['S1', 'Build'], detail: { step: 'Build', files: [{ path: 'C:/w/b.rs', how: 'write' }], commands: [], helpers: [{ key: 'helper one' }], ms: 3 * 60e3 + 400, tokens: 1200 } };
  assert.deepEqual(stepLies(good, truth), []);
  const lie = structuredClone(good); lie.detail.files = []; lie.detail.helpers = []; lie.detail.ms = 60e3; delete lie.detail.tokens;
  assert.deepEqual(stepLies(lie, truth), ['Build: file C:/w/b.rs (write) not shown', 'Build: helper "helper one" not shown', 'Build: time 60 s shown, 180 s in the transcript', 'Build: no tokens shown']);
  const cmd = structuredClone(good); cmd.detail.step = 'Read'; cmd.detail.files = [{ path: 'C:/w/a.rs', how: 'edit' }]; cmd.detail.helpers = []; cmd.detail.ms = 5 * 60e3; cmd.detail.commands = ['cargo check'];
  assert.deepEqual(stepLies(cmd, truth), ['Read: command "node --test" not shown']);
  assert.deepEqual(stepLies({ level: 'step', path: ['S1', 'Gone'], detail: { step: 'Gone' } }, truth), ['Gone: no such step in the transcript']);
});

test("today's tool has no plan view: every check fails on it", () => {
  const src = fs.readFileSync(path.join(TOOL, 'src', 'app.js'), 'utf8');
  const iface = src.slice(src.indexOf('window.__tool = {'), src.indexOf('window.__tool = {') + 4000);
  assert.ok(iface.length > 100 && !/\bplan\s*[:(]/.test(iface), "today's __tool has a plan member: the premise changed");
  assert.deepEqual(PV_IDS, ['C-081', 'C-082', 'C-083', 'C-084', 'C-085', 'C-086']);
  for (const id of PV_IDS) {
    const r = judge(id, null, null);
    assert.equal(r.pass, false, id); assert.match(r.value, /no plan view/, id);
  }
});

test('the judged checks: a true walk passes, each planted lie fails its own check', () => {
  const truth = planOfTranscript(lines, { live: false });
  const step = { level: 'step', path: ['S1', 'Build'], detail: { step: 'Build', files: [{ path: 'C:/w/b.rs', how: 'write' }], commands: [], helpers: [{ key: 'helper one' }], ms: 3 * 60e3, tokens: 9 } };
  const walk = [trueFolded(), sessionView(), step];
  for (const id of PV_IDS) assert.equal(judge(id, walk, { S1: truth }).pass, true, id + ' ' + judge(id, walk, { S1: truth }).value);
  const fold = trueFolded(); fold.links = fold.links.filter((l) => l.kind !== 'feeds');
  assert.equal(judge('C-082', [fold, sessionView(), step], { S1: truth }).pass, false);
  const sum = trueFolded(); sum.boxes[0].status = 'done';
  assert.equal(judge('C-083', [sum, sessionView(), step], { S1: truth }).pass, false);
  assert.match(judge('C-085', [trueFolded(), sessionView()], { S1: truth }).value, /no step level reached/);
  assert.match(judge('C-084', [sessionView()], {}).value, /no transcript for S1/);
  assert.equal(checks.length, 6);
  for (const c of checks) { assert.deepEqual(c.levels, [2]); assert.equal(typeof c.run, 'function'); assert.ok(c.floor && c.title); }
});

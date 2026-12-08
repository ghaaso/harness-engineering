// node --test glue/js/screen-now.test.mjs : the screen Now (ts-S8; pictures 01 and 10; R-001, R-092, R-095, R-103), logic only.
// The block above the tree (what needs him, the away link, Older, the layer control named "Fewer layers" and "More layers"),
// the tree as an indented list at 1000 px and less with each session's word and plan bar, and with a source removed
// "not known" and never a guess.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
const require = createRequire(import.meta.url);
const Screens = require('./screens.js');
const HERE = path.dirname(fileURLToPath(import.meta.url));

function load(extra = {}) {
  const window = { Screens, ...extra };
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-now.js'), 'utf8'), { window });
  return window;
}
const N = load().ScreenNow;
const plain = (x) => JSON.parse(JSON.stringify(x));

const st = (says, how = 'recorded', extra = {}) => ({ says, how, quote: false, record: how === 'not known' ? 'not known: not sent' : 'recorded in a.jsonl, line 1', ...extra });
const nk = (says) => st(says, 'not known');
const about = (session, value) => ({ session, fact: 'status', value });
// one row as picture::screens::now says it: title, word, plan, step, place
const row = (id, title, word, wordValue, plan, step, layer) => [
  st(title), st(word, 'worked out', { about: about(id, wordValue) }),
  plan === null ? nk('No plan record yet') : st(plan), step === null ? nk('Step: not known') : st(step), st('Layer ' + layer, 'worked out')
];
// what picture::screens::now says on a tree of three layers, as the glue lists it
function stopped(rows, folds, over = {}) {
  const head = [
    st('Harness architecture v2 design gaps stopped without a report.', 'worked out', { about: about('a', 'stopped with no report') }),
    st('No other session needs you', 'worked out'),
    nk('When it stopped: not known'),
    st('“Check what the reading sessions left and count tokens”'),
    nk('Why it stopped is not recorded.'),
    st('4 entries came in while you were away', 'worked out'),
    st('Layer 2 of 3', 'worked out'),
    st('2 of 28 you started', 'worked out'),
    st(rows.length + ' sessions and ' + folds.length + ' folds', 'worked out')
  ];
  Object.assign(head, over);
  return { statements: [...head, ...rows.flat(), ...folds.map((f) => st(f, 'recorded'))] };
}
const ROWS = [
  row('m', 'Session tool Rust migration orchestration', 'working', 'working', '3 of 6 steps', 'Start the picture of the screens', 1),
  row('s', 'Session tool screens from real sessions', 'working', 'working', 'No plan record yet', null, 2),
  row('r', 'Session tool repair under the screen', 'working', 'working', '0 of 5 steps', 'Read the review brief', 2),
  row('a', 'Harness architecture v2 design gaps', 'stopped, no report', 'stopped with no report', '1 of 4 steps', null, 1),
  row('g', 'Read the lost genetics and chemistry texts', 'new report', 'new report', '5 of 7 steps', null, 2)
];
const OUT = stopped(ROWS, ['3 reports', '2 finished sessions']);
const STATE = { view: { layer: { at: 2, of: 3 } } };

test('the statements are split by the count the screen gives: rows of five, then the folds', () => {
  const p = N.parts(OUT);
  assert.equal(p.rows.length, 5);
  assert.deepEqual(plain(p.rows.map((r) => r.title.says).slice(0, 2)), ['Session tool Rust migration orchestration', 'Session tool screens from real sessions']);
  assert.equal(p.rows[3].word.about.session, 'a');
  assert.deepEqual(plain(p.folds.map((f) => f.says)), ['3 reports', '2 finished sessions']);
  assert.equal(N.kind(p), 'stopped with no report');
  assert.equal(N.parts({ statements: OUT.statements.slice(0, 8) }), null, 'too few statements: not read');
  assert.equal(N.parts(null), null);
  const bad = stopped(ROWS, [], { 8: nk('What is on show: not known') });
  assert.equal(N.parts(bad), null, 'a count that is not known cannot divide the statements');
});

test('the block leads with what needs him, its two buttons, the away link, Older and the layer control', () => {
  const h = N.html(OUT, { narrow: false, state: STATE });
  assert.match(h, /<h2><span class="ic"[^>]*>!<\/span><span class="st mk-wo"[^>]*>Harness architecture v2 design gaps stopped without a report\./);
  assert.match(h, /class="det">.*When it stopped: not known.*&ldquo;|class="det">.*Check what the reading sessions left/);
  assert.match(h, /Why it stopped is not recorded\./);
  assert.match(h, /data-app>Open in the app</);
  assert.match(h, /data-open="tree" data-session="a">See its sessions</);
  assert.match(h, /data-open="away">4 entries came in while you were away/);
  assert.match(h, /data-open="older">Older</);
  assert.match(h, /aria-label="Fewer layers" aria-disabled="false"/);
  assert.match(h, /aria-label="More layers" aria-disabled="false"/);
  assert.match(h, /<b class="cnt">2 of 3<\/b>/);
  assert.match(h, /2 of 28 you started/);
  assert.doesNotMatch(h, /class="nl"/, 'the wide page has the tree, not the list');
});

test('a question that waits leads with the question mark and opens the question screen', () => {
  const out = stopped([], [], { 0: st('Kit build coordinator is asking you a question.', 'worked out', { about: about('p1', 'asks you') }) });
  const h = N.html(out, { narrow: false });
  assert.match(h, /class="ic ask"[^>]*>\?</);
  assert.match(h, /data-open="question" data-session="p1"/);
});

test('with no session asking, the line says so and there is no headline or buttons', () => {
  const out = stopped(ROWS.slice(0, 1), [], { 0: st('No session is asking you a question.', 'worked out') });
  const h = N.html(out, { narrow: false });
  assert.match(h, /No session is asking you a question\./);
  assert.doesNotMatch(h, /Open in the app|See its sessions|<h2>/);
  assert.match(h, /data-open="away"/, 'the away link stays');
});

test('at 1000 px the tree is an indented list: every session in order, each with its word and bar', () => {
  const h = N.html(OUT, { narrow: true, state: STATE });
  const items = [...h.matchAll(/<li class="d(\d)"[^>]*>(.*?)<\/li>/g)];
  assert.equal(items.length, 5, 'every session of the tree');
  assert.deepEqual(items.map((m) => m[1]), ['1', '2', '2', '1', '2'], 'indented by layer');
  const text = items.map((m) => m[2].replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' '));
  assert.match(text[0], /Session tool Rust migration orchestration working 3 of 6 steps Start the picture of the screens/);
  assert.match(text[3], /Harness architecture v2 design gaps stopped, no report 1 of 4 steps/);
  assert.match(text[4], /new report/);
  assert.match(items[0][2], /<span class="pb" role="img" aria-label="3 of 6 steps"><i class="on"><\/i><i class="on"><\/i><i class="on"><\/i><i><\/i><i><\/i><i><\/i><\/span>/);
  assert.match(items[2][2], /aria-label="0 of 5 steps"><i><\/i><i><\/i><i><\/i><i><\/i><i><\/i>/);
  assert.equal([...h.matchAll(/class="fold"/g)].length, 2, 'the folds stand in the list too');
  assert.match(h, /Fewer layers/);
});

test('a plan that is not known has no bar and says so; a word that is not known is drawn with its question mark', () => {
  const rows = [
    row('s', 'No plan', 'working', 'working', null, null, 1),
    ['Unread', 'Status: not known', 'No plan record yet', 'Step: not known', 'Layer 1'].map((t, i) => (i === 4 ? st(t, 'worked out') : nk(t)))
  ];
  rows[1][1] = { ...rows[1][1], about: { session: 'u', fact: 'status' } };
  const h = N.html(stopped(rows, []), { narrow: true, state: STATE });
  assert.doesNotMatch(h, /class="pb"/, 'no bar is made up');
  assert.doesNotMatch(h, /class="stp"/, 'no step is made up');
  assert.match(h, /class="st mk-nk"[^>]*><i class="q"[^>]*>\?<\/i> No plan record yet/);
  assert.match(h, /class="st mk-nk"[^>]*><i class="q"[^>]*>\?<\/i> Status: not known/);
});

test('with every source removed the screen is not known: no row, no bar, no value', () => {
  const gone = { statements: [
    nk('What needs you: not known'), nk('Others that need you: not known'), nk('When it asked or stopped: not known'), nk('The step it was on: not known'),
    nk('What it asked or why it stopped: not known'), nk('While you were away: not known'), nk('Layer: not known'), nk('What this reading covers: not known'), nk('What is on show: not known')] };
  assert.equal(N.html(gone, { narrow: true }), null, 'the frame’s plain renderer says each statement is not known');
  const el = { innerHTML: '' };
  N.render(el, gone);
  assert.match(el.innerHTML, /class="sts"/);
  assert.equal([...el.innerHTML.matchAll(/class="st mk-nk"/g)].length, 9);
  assert.doesNotMatch(el.innerHTML, /class="pb"|class="nl"/);
  const none = { innerHTML: '' };
  N.render(none, null);
  assert.match(none.innerHTML, /What this screen says: not known/);
});

test('every text is escaped', () => {
  const rows = [row('x', '<img src=x onerror=alert(1)>', 'working', 'working', '1 of 2 steps', '"><script>x</script>', 1)];
  const h = N.html(stopped(rows, []), { narrow: true });
  assert.doesNotMatch(h, /<img|<script/);
  assert.match(h, /&lt;img src=x onerror=alert\(1\)&gt;/);
});

// a fake page for the layer control and the mount
function fakePage(width = 1870) {
  const doc = { events: [], listeners: {}, dispatchEvent(e) { this.events.push(e); return true; } };
  const node = () => ({ innerHTML: '', style: {}, listeners: {}, addEventListener(t, f) { this.listeners[t] = f; } });
  const stage = { clientWidth: width, inserted: null, insertBefore(el, ref) { this.inserted = [el, ref]; } };
  const pic = node();
  doc.createElement = () => node();
  const button = (attrs) => ({ hasAttribute: (a) => a in attrs, getAttribute: (a) => attrs[a] ?? null });
  const sent = [];
  let reads = [], stateNow = { view: { layer: { at: 2, of: 3 } } };
  const io = { doc, stage, pic, read: (l) => { reads.push(l); return OUT; }, state: () => stateNow, send: (d) => sent.push(d) };
  return { doc, stage, pic, io, button, sent, reads: () => reads, setState: (s) => { stateNow = s; } };
}
const click = (m, b) => m.host.listeners.click({ target: { closest: () => b } });
class Key { constructor(t, o) { this.type = t; this.key = o.key; } }

test('the layer buttons press the keys the keyboard uses, and a disabled one presses nothing', () => {
  const w = load({ KeyboardEvent: Key }); const NN = w.ScreenNow;
  const p = fakePage();
  const m = NN.mount(p.io);
  m.refresh();
  click(m, p.button({ 'data-layer': '+', 'aria-disabled': 'false' }));
  click(m, p.button({ 'data-layer': '-', 'aria-disabled': 'false' }));
  click(m, p.button({ 'data-layer': '+', 'aria-disabled': 'true' }));
  assert.deepEqual(p.doc.events.map((e) => [e.type, e.key]), [['keydown', '+'], ['keydown', '-']]);
  p.setState({ view: { layer: { at: 3, of: 3 } } });
  assert.match(m.refresh().innerHTML, /aria-label="More layers" aria-disabled="true"/);
  p.setState({ view: { layer: { at: 1, of: 3 } } });
  assert.match(m.refresh().innerHTML, /aria-label="Fewer layers" aria-disabled="true"/);
});

test('the mount puts the block above the tree and follows the picture’s layer', () => {
  const p = fakePage();
  const m = N.mount(p.io);
  assert.equal(p.stage.inserted[1], p.pic, 'inserted before the tree');
  assert.equal(m.host.id, 'nowblock');
  m.refresh();
  assert.deepEqual(p.reads(), [2], 'the screen is asked for the layer the picture is on');
  assert.match(m.host.innerHTML, /<b class="cnt">2 of 3<\/b>/);
  assert.equal(p.pic.style.display, '', 'the tree stays at 1870 px');
  assert.doesNotMatch(m.host.innerHTML, /class="nl"/);
});

test('at 1000 px the tree gives way to the list, and back when it is wider', () => {
  const p = fakePage(1000);
  const m = N.mount(p.io);
  m.refresh();
  assert.equal(p.pic.style.display, 'none');
  assert.equal([...m.host.innerHTML.matchAll(/<li class="d\d"/g)].length, 5);
  p.stage.clientWidth = 1001;
  m.refresh();
  assert.equal(p.pic.style.display, '');
  assert.doesNotMatch(m.host.innerHTML, /class="nl"/);
});

test('with no reading the mount says not known and keeps the tree', () => {
  const p = fakePage();
  p.io.read = () => { throw new Error('no module'); };
  const m = N.mount(p.io);
  assert.match(m.refresh().innerHTML, /What needs you: not known/);
  assert.equal(p.pic.style.display, '');
  p.io.state = () => { throw new Error('no state'); };
  p.io.read = () => null;
  assert.match(N.mount(p.io).refresh().innerHTML, /mk-nk/);
});

test('buttons open another screen with the session they name, and the app button says why it cannot act', () => {
  const p = fakePage();
  const m = N.mount(p.io);
  m.refresh();
  click(m, p.button({ 'data-open': 'tree', 'data-session': 'a' }));
  click(m, p.button({ 'data-open': 'away' }));
  click(m, p.button({ 'data-open': 'older' }));
  assert.deepEqual(plain(p.sent), [{ screen: 'tree', args: { session: 'a' } }, { screen: 'away', args: {} }, { screen: 'older', args: {} }]);
  const why = { textContent: '' };
  const host = { querySelector: (s) => (s === '[data-why]' ? why : null) };
  const f = N.render; void f;
  const w = load(); // the app button
  const handler = (() => { let h; const el = { innerHTML: '', addEventListener: (t, fn) => { h = fn; }, querySelector: host.querySelector }; w.ScreenNow.render(el, OUT); return h; })();
  handler({ target: { closest: () => p.button({ 'data-app': '' }) } });
  assert.match(why.textContent, /Opening a session in the app is not connected/);
});

test('the slot is given to the frame under its own name', () => {
  const calls = [];
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-now.js'), 'utf8'), { window: { Screens: { slot: (n, fn) => calls.push([n, typeof fn]) } } });
  assert.deepEqual(calls, [['now', 'function']]);
});

test('no path, user name or project name of this machine is in the screen', () => {
  const src = fs.readFileSync(path.join(HERE, 'screen-now.js'), 'utf8');
  assert.doesNotMatch(src, /[A-Z]:[\\/]|\/Users\/|harness-engineering|FixFlow|\.claude/);
});

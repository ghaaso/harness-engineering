// node --test glue/js/screen-away.test.mjs : the renderer of While you were away (ts-S11; R-096), logic only.
// It reads the statements in the order picture::screens::away gives them, draws each with its mark, quotes a report as it
// was written, posts Mark all as seen and says only what the server answered, and says not known where the data does not say.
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
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-away.js'), 'utf8'), { window });
  return window;
}
const X = load().ScreenAway;
const st = (says, how = 'recorded', extra = {}) => ({ says, how, quote: false, record: how === 'not known' ? 'not known: not sent' : 'recorded in p2.jsonl, line 3', ...extra });
const ABOUT = { about: { session: 'p1', fact: 'status', value: 'stopped with no report' } };
// what picture::screens::away says on a stretch with two trees: five entries in the first, one in the second
const FIVE = { statements: [
  st('Mon 19:28 to 02:52 \u00b7 7 h 24 min with no message from you in this project', 'worked out'),
  st('Harness architecture v2 design gaps'), st('stopped with no report', 'worked out', ABOUT), st('2 entries', 'worked out'),
  st('?', 'not known'), st('stopped', 'worked out'), st('Harness architecture v2 design gaps'), st('It was on the step \u201cCheck what the reading sessions left\u201d. Why it stopped is not recorded.', 'worked out'),
  st('Mon 23:22'), st('reported', 'worked out'), st('Read the lost genetics and chemistry texts'), st('\u201cThe reading successor wrote nine new entries.\u201d', 'recorded', { quote: true }),
  st('Session tool Rust migration orchestration'), st('working', 'worked out', { about: { session: 'p9', fact: 'status', value: 'working' } }), st('1 entry', 'worked out'),
  st('Mon 23:23'), st('reported', 'worked out'), st('Rust or C++ for each part'), st('\u201cDecision written.\u201d', 'recorded', { quote: true }),
  st('5 while you were away, each passed on the next try', 'worked out')
] };

test('the stretch, each tree with its entries and the refusals are drawn with their marks and the report as quoted', () => {
  const p = X.parts(FIVE);
  assert.equal(p.trees.length, 2);
  assert.equal(p.trees[0].entries.length, 2);
  assert.equal(p.trees[1].entries.length, 1);
  const h = X.html(FIVE);
  assert.match(h, /While you were away<\/h1>/);
  assert.match(h, /Mon 19:28 to 02:52 &middot;|Mon 19:28 to 02:52 \u00b7 7 h 24 min with no message from you in this project/);
  assert.match(h, /<span class="st mk-wo"[^>]*>stopped<\/span>/);
  assert.match(h, /\u201cThe reading successor wrote nine new entries\.\u201d/);
  assert.match(h, /Newest first/);
  assert.match(h, />Mark all as seen</);
  assert.match(h, /data-open="p1"/, 'a tree opens the session its state is about');
  assert.match(h, /Refused calls<\/h2><p><span class="st mk-wo"[^>]*>5 while you were away, each passed on the next try/);
  assert.match(h, /<i class="q" aria-hidden="true">\?<\/i> \?/, 'a time no record gives is drawn as not known');
});

test('data that does not add up, or was not read, is drawn plainly', () => {
  assert.equal(X.html(null), null);
  assert.equal(X.html({ statements: [st('x')] }), null);
  const bad = { statements: [st('s'), st('t'), st('u'), st('3 entries', 'worked out'), st('r')] };
  assert.equal(X.html(bad), null, 'a count that promises more than there is');
  const worse = { statements: [st('s'), st('t'), st('u'), st('no count'), st('r')] };
  assert.equal(X.html(worse), null);
});

test('with the stretch not known the screen says so and offers nothing to mark', () => {
  const nk = { statements: [st('While you were away: not known', 'not known'), st('Refused calls while you were away: not known', 'not known')] };
  const h = X.html(nk);
  assert.match(h, /Nothing can be said about the time you were away/);
  assert.match(h, /data-seen disabled/);
  assert.match(h, /mk-nk/);
  const none = { statements: [st('7 h 24 min with no message from you in this project', 'worked out'), st('None while you were away', 'worked out')] };
  assert.match(X.html(none), /Nothing new while you were away/);
});

function fakeEl() {
  const node = (o = {}) => ({ textContent: '', listeners: {}, addEventListener(t, f) { this.listeners[t] = f; }, setAttribute() {}, ...o });
  const state = node(), el = node();
  el.querySelector = (sel) => (sel === '[data-state]' ? state : null);
  el.click = (b) => el.listeners.click({ target: { closest: () => b } });
  const button = (attr, value) => ({ hasAttribute: (a) => a === attr, getAttribute: () => value });
  return { el, state, button };
}
const settle = () => new Promise((r) => setTimeout(r, 0));
function docWith(events) { return { dispatchEvent: (e) => events.push({ type: e.type, detail: e.detail }) }; }

test('Mark all as seen posts the mark and says only what the server answered', async () => {
  const events = [];
  const w = load({ document: docWith(events), CustomEvent: class { constructor(type, o) { this.type = type; this.detail = o.detail; } } });
  const a = fakeEl(), posted = [];
  w.ScreenAway.render(a.el, FIVE, {}, { post: (b) => { posted.push(b); return Promise.resolve({ status: 200 }); } });
  a.el.click(a.button('data-seen'));
  await settle();
  assert.deepEqual(JSON.parse(JSON.stringify(posted)), [{ all: true }]);
  assert.match(a.state.textContent, /Marked all as seen/);
  assert.deepEqual(events.map((e) => e.type), ['screens:seen']);
  for (const [status, want] of [[0, /Not marked: the program did not answer/], [403, /Not marked: the program refused it \(403\)/]]) {
    const b = fakeEl(), ev = [];
    const w2 = load({ document: docWith(ev), CustomEvent: class { constructor(type, o) { this.type = type; this.detail = o.detail; } } });
    w2.ScreenAway.render(b.el, FIVE, {}, { post: () => Promise.resolve({ status }) });
    b.el.click(b.button('data-seen'));
    await settle();
    assert.match(b.state.textContent, want);
    assert.doesNotMatch(b.state.textContent, /Marked all/);
    assert.equal(ev.length, 0, 'nothing is said to be seen when the server did not accept it');
  }
});

test('the session button opens the session through screens:open', () => {
  const events = [];
  const w = load({ document: docWith(events), CustomEvent: class { constructor(type, o) { this.type = type; this.detail = o.detail; } } });
  const a = fakeEl();
  w.ScreenAway.render(a.el, FIVE, {}, { post: () => Promise.resolve({ status: 200 }) });
  a.el.click(a.button('data-open', 'p1'));
  assert.deepEqual(JSON.parse(JSON.stringify(events)), [{ type: 'screens:open', detail: { screen: 'session', args: { session: 'p1' } } }]);
});

test('the slot is given to the frame and a screen read with nothing is drawn plainly', () => {
  const w = load();
  assert.equal(typeof Screens.renderer('away'), 'function');
  const a = fakeEl();
  w.ScreenAway.render(a.el, { statements: [] }, {}, {});
  assert.match(a.el.innerHTML, /What this screen says: not known/);
});

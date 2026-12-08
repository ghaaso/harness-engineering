// node --test glue/js/screen-stop.test.mjs : the renderer of the stop dialog (ts-S14; R-102, R-103), logic only.
// It draws what stops, the helpers running and what stays with their marks, posts the stop for this session and says
// only what the server reports, offers Undo while the stop has not gone, and says not known where the data does not say.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
const require = createRequire(import.meta.url);
const Screens = require('./screens.js');
const Receipts = require('./receipts.js');
const HERE = path.dirname(fileURLToPath(import.meta.url));

function load(extra = {}) {
  const window = { Screens, Receipts, ...extra };
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-stop.js'), 'utf8'), { window });
  return window;
}
const X = load().ScreenStop;

const st = (says, how = 'recorded') => ({ says, how, quote: false, record: how === 'not known' ? 'not known: not sent' : 'recorded in p1.jsonl, line 3' });
// what picture::screens::stop says on the planted stop and on a session of five steps
const WORKING = { statements: [
  st('Session tool repair under the screen is working on step 1 of 5, “Read the review brief”', 'worked out'),
  st('It has no helper running', 'worked out'),
  st('Your stop: not known', 'not known')
] };
const WITH_HELPER = { statements: [
  st('Kit build coordinator is working', 'worked out'),
  st('It has 1 helper running', 'worked out'),
  st('collect: plant operation texts keeps working: it is a session of its own', 'worked out'),
  st('The stop: not known', 'not known')
] };
const NOT_WORKING = { statements: [
  st('Kit build coordinator is not in a turn now: there is no turn to stop', 'worked out'),
  st('It has no helper running', 'worked out'),
  st('The stop: not known', 'not known')
] };

test('the dialog says what stops, what stays and the helpers running, each with its mark', () => {
  const h = X.html(WITH_HELPER);
  assert.match(h, /Stop this session’s turn\?/);
  assert.match(h, /<span class="st mk-wo"[^>]*>Kit build coordinator is working</);
  assert.match(h, /What it has written stays, and nothing is undone\. <span class="st mk-wo"[^>]*>It has 1 helper running</);
  assert.match(h, /What stays:<\/p><ul><li><span class="st mk-wo"[^>]*>collect: plant operation texts keeps working/);
  assert.match(h, /saved, delivered and stopped, each one only when it has happened/);
  assert.match(h, />Keep it running</);
  assert.match(h, /class="stop" data-stop>Stop the turn</);
  assert.doesNotMatch(X.html(WORKING), /What stays/, 'no list when nothing stays');
  assert.match(X.html(WORKING), /It has no helper running/);
});

test('a session with no turn, or none known, cannot be stopped and says why when asked', () => {
  assert.match(X.html(NOT_WORKING), /data-stop aria-disabled="true"/);
  const nk = { statements: [st('What stops: not known', 'not known'), st('Helpers running: not known', 'not known'), st('The stop: not known', 'not known')] };
  assert.match(X.html(nk), /data-stop aria-disabled="true"/);
  assert.match(X.html(nk), /mk-nk/);
  assert.doesNotMatch(X.html(WORKING), /data-stop aria-disabled/);
  assert.equal(X.html(null), null);
  assert.equal(X.html({ statements: [st('x')] }), null);
});

function fakeEl(disabled) {
  const node = (o = {}) => ({ textContent: '', listeners: {}, children: [], addEventListener(t, f) { this.listeners[t] = f; }, appendChild(c) { this.children.push(c); }, setAttribute() {}, getAttribute() { return null; }, ...o });
  const state = node(), stop = node({ getAttribute: (a) => (a === 'aria-disabled' && disabled ? 'true' : null) }), el = node();
  el.querySelector = (sel) => (sel === '[data-state]' ? state : sel === '[data-stop]' ? stop : null);
  const button = (attr) => ({ hasAttribute: (a) => a === attr });
  el.click = (b) => el.listeners.click({ target: { closest: () => b } });
  return { el, state, button };
}
function fakeIo(reply, events = []) {
  const io = { posted: [], listeners: [], closed: 0 };
  io.post = (body) => { io.posted.push(body); return Promise.resolve(reply); };
  io.listen = (fn) => { io.listeners.push(fn); events.forEach((e) => fn(e)); return () => { io.closed += 1; }; };
  return io;
}
const plain = (x) => JSON.parse(JSON.stringify(x));
const settle = () => new Promise((r) => setTimeout(r, 0));
const doc = () => ({ createElement: () => ({ setAttribute() {}, set type(v) {}, textContent: '' }), dispatchEvent() {} });

test('Stop the turn posts the stop for this session and says only what the server reports', async () => {
  const w = load({ document: doc() });
  const { el, state, button } = fakeEl(false);
  const io = fakeIo({ status: 200, body: { id: 's1', state: 'accepted' } });
  w.ScreenStop.render(el, WORKING, { args: { session: 'p1' } }, io);
  el.click(button('data-stop'));
  await settle();
  assert.deepEqual(plain(io.posted), [{ kind: 'stop', session: 'p1', text: '' }]);
  assert.match(state.textContent, /Stop for the session accepted\. It goes to the session in 8 s unless you undo it; not yet delivered/);
  assert.equal(state.children.length, 1, 'Undo is offered while the stop has not gone');
  assert.doesNotMatch(state.textContent, /applied|aborted/);
  io.listeners[0]({ id: 's1', state: 'delivered' });
  assert.match(state.textContent, /reached the session\. Not yet applied/);
  io.listeners[0]({ id: 's1', state: 'applied' });
  assert.match(state.textContent, /applied: the session aborted its running turn/);
  assert.equal(io.closed, 1);
});

test('Undo posts the undo; a stop that met no running turn says too late; a refusal says why', async () => {
  const w = load({ document: doc() });
  const a = fakeEl(false), io = fakeIo({ status: 200, body: { id: 's2', state: 'accepted' } });
  w.ScreenStop.render(a.el, WORKING, { args: { session: 'p1' } }, io);
  a.el.click(a.button('data-stop'));
  await settle();
  io.post = (body) => { io.posted.push(body); return Promise.resolve({ status: 200, body: { id: 's2', state: 'undone' } }); };
  a.el.click(a.button('data-undo'));
  await settle();
  assert.deepEqual(io.posted.map((b) => b.kind), ['stop', 'undo-stop']);
  assert.match(a.state.textContent, /Undone: the stop for the session was taken back before it was sent/);
  for (const [reply, want] of [
    [{ status: 200, body: { id: 's3', state: 'too-late', reason: 'no turn was running' } }, /came too late: no turn was running/],
    [{ status: 409, body: { state: 'refused', reason: 'it is not going' } }, /was refused: it is not going/],
    [{ status: 200, body: { id: 's4', state: 'saved' } }, /saved in the outbox\. Nothing carries it into the session/]
  ]) {
    const b = fakeEl(false), jo = fakeIo(reply);
    w.ScreenStop.render(b.el, WORKING, { args: { session: 'p1' } }, jo);
    b.el.click(b.button('data-stop'));
    await settle();
    assert.match(b.state.textContent, want);
    assert.doesNotMatch(b.state.textContent, /reached the session|aborted/);
    assert.equal(b.state.children.length, 0);
  }
});

test('a disabled stop and a dialog with no session post nothing and say why', async () => {
  const w = load({ document: doc() });
  const io = fakeIo({ status: 200, body: { id: 'x', state: 'saved' } });
  const a = fakeEl(true);
  w.ScreenStop.render(a.el, NOT_WORKING, { args: { session: 'p1' } }, io);
  a.el.click(a.button('data-stop'));
  assert.match(a.state.textContent, /There is no turn to stop/);
  const b = fakeEl(false);
  w.ScreenStop.render(b.el, WORKING, { args: {} }, io);
  b.el.click(b.button('data-stop'));
  assert.match(b.state.textContent, /no session is named/);
  await settle();
  assert.deepEqual(io.posted, []);
});

test('Keep it running goes back with the frame’s own Esc', () => {
  const sent = [];
  class Key { constructor(t, o) { this.type = t; this.key = o.key; } }
  const w = load({ document: { dispatchEvent: (e) => sent.push([e.type, e.key]) }, KeyboardEvent: Key });
  const { el, button } = fakeEl(false);
  w.ScreenStop.render(el, WORKING, { args: { session: 'p1' } }, fakeIo({ status: 200, body: null }));
  el.click(button('data-keep'));
  assert.deepEqual(sent, [['keydown', 'Escape']]);
});

test('every text is escaped and a screen that was not read is the frame’s plain one', () => {
  const l = WITH_HELPER.statements.map((s) => ({ ...s }));
  l[0].says = '<b onclick=x>'; l[2].says = '"><i>';
  const h = X.html({ statements: l });
  assert.doesNotMatch(h, /<b onclick|"><i>/);
  const el = { innerHTML: '' };
  X.render(el, { statements: [], error: 'the data could not be read' }, { args: {} });
  assert.match(el.innerHTML, /What this screen says: not known/);
});

test('the slot is given to the frame under its own name', () => {
  const calls = [];
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-stop.js'), 'utf8'), { window: { Screens: { slot: (n, fn) => calls.push([n, typeof fn]) } } });
  assert.deepEqual(calls, [['stop', 'function']]);
});

// node --test glue/js/screen-question.test.mjs : the renderer of the screen A question (ts-S14; R-095, R-103), logic only.
// It draws the Rust screen's statements with their marks, offers the answers the session offers, sends the answer to
// /outbox and says only what the server reports, and with no question or no source says not known.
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
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-question.js'), 'utf8'), { window });
  return window;
}
const Q = load().ScreenQuestion;

const st = (says, how = 'recorded', extra = {}) => ({ says, how, quote: false, record: how === 'not known' ? 'not known: not sent' : 'recorded in p1.jsonl, line 80', ...extra });
// what picture::screens::question says on the planted question, as the glue lists it
const WAITING = { statements: [
  st('Kit build coordinator is asking you a question', 'worked out'),
  st('Asked 05:26, waiting 20 min', 'worked out'),
  st('Which way shall I go on?'),
  st('“Two ways to go on.”', 'recorded', { quote: true }),
  st('It offers 2 answers'),
  st('The first'), st('The second'),
  st('Your answer: not known', 'not known')
] };

test('the question, its report and the answers it offers are drawn, each with its mark', () => {
  const h = Q.html(WAITING);
  assert.match(h, /<h2><span class="st mk-wo"[^>]*>Kit build coordinator is asking you a question/);
  assert.match(h, /class="when"><span class="st mk-wo"[^>]*>Asked 05:26, waiting 20 min/);
  assert.match(h, /<h3><span class="st mk-rec"[^>]*>Which way shall I go on\?/);
  assert.match(h, /<blockquote><span class="st mk-q"[^>]*>“Two ways to go on\.”/);
  assert.deepEqual([...h.matchAll(/data-pick="([^"]*)"/g)].map((m) => m[1]), ['The first', 'The second']);
  assert.match(h, /Send answer/);
  assert.match(h, /Write your answer, or pick one above/);
  assert.match(h, /saved, delivered and applied, each one only when it has happened/);
  assert.match(h, /data-app>Open in the app instead/);
  assert.match(h, /data-state[^>]*><span class="st mk-nk"[^>]*><i class="q"[^>]*>\?<\/i> Your answer: not known/, 'no state is said before one happened');
});

test('a question with no offered answer has the box and no chip', () => {
  const h = Q.html({ statements: [WAITING.statements[0], WAITING.statements[1], WAITING.statements[2], WAITING.statements[3], st('It offers no answer'), WAITING.statements[7]] });
  assert.doesNotMatch(h, /data-pick/);
  assert.match(h, /data-text/);
  assert.match(h, /It offers no answer/);
});

test('a session that does not ask has no box and no sent answer', () => {
  const none = { statements: [
    st('Kit build coordinator is not asking you a question now', 'worked out'), st('No question is waiting', 'worked out'),
    st('No question is waiting', 'worked out'), st('No question is waiting, so no report is quoted', 'worked out'),
    st('No question is waiting, so no answers are offered', 'worked out'), st('Your answer: not known', 'not known')] };
  const h = Q.html(none);
  assert.doesNotMatch(h, /data-text|data-send|data-pick/);
  assert.match(h, /not asking you a question now/);
});

test('with the sources removed the screen says not known and offers no box', () => {
  const nk = (w) => st(w + ': not known', 'not known');
  const gone = { statements: [nk('Asking you'), nk('When it asked'), nk('The question'), nk('The report before it'), nk('The answers it offers'), nk('Your answer')] };
  const h = Q.html(gone);
  assert.equal([...h.matchAll(/class="st mk-nk"/g)].length, 3, "asking, when and the question: each not known");
  assert.doesNotMatch(h, /data-send|data-text/);
  assert.equal(Q.html(null), null, 'a screen that was not read is the frame’s plain renderer');
  assert.equal(Q.html({ statements: [] }), null);
  const el = { innerHTML: '' };
  Q.render(el, { statements: [], error: 'the data could not be read' }, { args: {} });
  assert.match(el.innerHTML, /What this screen says: not known/);
});

test('every text is escaped', () => {
  const l = WAITING.statements.map((s) => ({ ...s }));
  l[2].says = '<img src=x onerror=alert(1)> & "q"'; l[5].says = '"><script>x</script>';
  const h = Q.html({ statements: l });
  assert.doesNotMatch(h, /<img|<script/);
  assert.match(h, /&lt;img src=x onerror=alert\(1\)&gt; &amp; &quot;q&quot;/);
  assert.match(h, /data-pick="&quot;&gt;&lt;script&gt;x&lt;\/script&gt;"/);
});

// a fake page: nodes with what the renderer uses
function fakeEl() {
  const node = (o = {}) => ({ value: '', innerHTML: '', textContent: '', listeners: {}, focus() { this.focused = true; }, addEventListener(t, f) { this.listeners[t] = f; }, ...o });
  const text = node(), state = node(), el = node();
  el.querySelector = (sel) => (sel === '[data-text]' ? text : sel === '[data-state]' ? state : null);
  const button = (attr, value) => ({ hasAttribute: (a) => a === attr, getAttribute: () => value });
  el.click = (b) => el.listeners.click({ target: { closest: () => b } });
  return { el, text, state, button };
}
function fakeIo(reply, events = []) {
  const io = { posted: [], listeners: [], closed: 0 };
  io.post = (body) => { io.posted.push(body); return Promise.resolve(reply); };
  io.listen = (fn) => { io.listeners.push(fn); events.forEach((e) => fn(e)); return () => { io.closed += 1; }; };
  return io;
}
const plain = (x) => JSON.parse(JSON.stringify(x));
const settle = () => new Promise((r) => setTimeout(r, 0));

test('picking an answer fills the box; sending posts it for this session and says only what the server reports', async () => {
  const { el, text, state, button } = fakeEl();
  const io = fakeIo({ status: 200, body: { id: 'a1', state: 'accepted' } });
  Q.render(el, WAITING, { args: { session: 'p1' } }, io);
  el.click(button('data-pick', 'The second'));
  assert.equal(text.value, 'The second');
  el.click(button('data-send'));
  await settle();
  assert.deepEqual(plain(io.posted), [{ kind: 'answer', session: 'p1', text: 'The second' }]);
  assert.match(state.innerHTML, /accepted\. Waiting for the session to take it; not yet delivered/);
  assert.doesNotMatch(state.innerHTML, /applied/);
  // the relay's events move it forward, one state at a time, and the stream is closed at the last
  io.listeners[0]({ id: 'a1', state: 'delivered' });
  assert.match(state.innerHTML, /reached the session\. Not yet applied/);
  assert.equal(io.closed, 0);
  io.listeners[0]({ id: 'a1', state: 'applied' });
  assert.match(state.innerHTML, /applied: the session started a turn with it/);
  assert.equal(io.closed, 1);
});

test('a server with no relay says saved and nothing more; a refusal and a dead server say so', async () => {
  for (const [reply, want] of [
    [{ status: 200, body: { id: 'a2', state: 'saved' } }, /saved in the outbox\. Nothing carries it into the session/],
    [{ status: 409, body: { state: 'refused', reason: 'it does not wait for you now' } }, /was refused: it does not wait for you now/],
    [{ status: 0, body: null }, /failed: the tool.s server did not answer/]
  ]) {
    const { el, text, state, button } = fakeEl();
    const io = fakeIo(reply);
    Q.render(el, WAITING, { args: { session: 'p1' } }, io);
    text.value = '  Start now ';
    el.click(button('data-send'));
    await settle();
    assert.equal(io.posted[0].text, 'Start now');
    assert.match(state.innerHTML, want);
    assert.doesNotMatch(state.innerHTML, /delivered and applied|reached the session/);
    assert.equal(io.listeners.length, 0, 'nothing to wait for');
  }
});

test('an empty answer, a missing session and the app button post nothing and say why', async () => {
  const { el, text, state, button } = fakeEl();
  const io = fakeIo({ status: 200, body: { id: 'x', state: 'saved' } });
  Q.render(el, WAITING, { args: { session: 'p1' } }, io);
  text.value = '   ';
  el.click(button('data-send'));
  assert.match(state.innerHTML, /Write an answer first/);
  el.click(button('data-app'));
  assert.match(state.innerHTML, /Opening a session in the app is not connected/);
  const b = fakeEl();
  Q.render(b.el, WAITING, { args: {} }, io);
  b.text.value = 'x';
  b.el.click(b.button('data-send'));
  assert.match(b.state.innerHTML, /no session is named/);
  await settle();
  assert.deepEqual(io.posted, []);
});

test('Ctrl+Enter in the box sends', async () => {
  const { el, text, button } = fakeEl();
  const io = fakeIo({ status: 200, body: { id: 'k', state: 'saved' } });
  Q.render(el, WAITING, { args: { session: 'p1' } }, io);
  text.value = 'Go on';
  let prevented = false;
  text.listeners.keydown({ key: 'Enter', ctrlKey: true, preventDefault() { prevented = true; } });
  await settle();
  assert.equal(prevented, true);
  assert.deepEqual(plain(io.posted), [{ kind: 'answer', session: 'p1', text: 'Go on' }]);
  text.listeners.keydown({ key: 'Enter', ctrlKey: false, preventDefault() { throw new Error('plain Enter is the box’s'); } });
  void button;
});

test('the slot is given to the frame under its own name', () => {
  const calls = [];
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-question.js'), 'utf8'), { window: { Screens: { slot: (n, fn) => calls.push([n, typeof fn]) } } });
  assert.deepEqual(calls, [['question', 'function']]);
});

// node --test glue/js/screen-handover.test.mjs : the renderer of Hand over (ts-S11; R-100), logic only.
// The list is the statements as the records make them, no model text; each row has a tick; the copied and the saved text
// hold the ticked rows only; a row that is only "not known" starts unticked.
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
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-handover.js'), 'utf8'), { window });
  return window;
}
const X = load().ScreenHandover;
const st = (says, how = 'recorded') => ({ says, how, quote: false, record: how === 'not known' ? 'not known: not sent' : 'recorded in p1.jsonl, line 3' });
// what picture::screens::handover says on a stopped tree with a report not picked up and a meter that is not known
const LIST = { statements: [
  st('Put together from the records as read at 02:58', 'recorded'),
  st('1 row', 'worked out'), st('Harness architecture v2 design gaps'), st('Stopped without a report, on the step \u201cCheck\u201d. Why is not recorded. Your last word to it, Mon 19:28: \u201cstart when limit resets\u201d', 'worked out'),
  st('1 row', 'worked out'), st('Read the lost texts'), st('Reported Mon 23:22: \u201cNine new entries.\u201d', 'worked out'),
  st('None', 'worked out'),
  st('2 rows', 'worked out'), st('Harness architecture v2 design gaps and the 6 it started'), st('98.1 M of 110 M, 89 % of the cap.', 'worked out'),
  st('Your plan\u2019s meter'), st('The plan\u2019s meter: not known', 'not known')
] };

test('the four sections are drawn in order, each row with its tick, its title and what it says with their marks', () => {
  const p = X.parts(LIST);
  assert.deepEqual(JSON.parse(JSON.stringify(p.sections.map((s) => s.rows.length))), [1, 1, 0, 2]);
  const h = X.html(LIST);
  assert.match(h, /Hand over<\/h1>/);
  assert.match(h, /No model wrote any of it\. Untick what you do not want to pass on/);
  assert.ok(h.indexOf('Needs a person') < h.indexOf('Reported and not picked up') && h.indexOf('Reported and not picked up') < h.indexOf('>Running<') && h.indexOf('>Running<') < h.indexOf('>Tokens<'));
  assert.match(h, /their coordinator stopped after they came in/);
  assert.match(h, /<p class="none">None\.<\/p>/, 'a section with no row says none');
  assert.match(h, /data-row="0:0" checked/);
  assert.match(h, /data-row="3:1" aria-label/, 'the row that is only not known is not ticked');
  assert.doesNotMatch(h, /data-row="3:1" checked/);
  assert.match(h, />Save as a file</);
  assert.match(h, /class="copy" data-copy>Copy as text</);
});

test('the copied text holds the ticked rows only, as the records said them', () => {
  const p = X.parts(LIST);
  const all = X.textOf(p, {});
  assert.match(all, /^Hand over\nPut together from the records as read at 02:58\.\n/);
  assert.match(all, /\nNeeds a person\n- Harness architecture v2 design gaps: Stopped without a report/);
  assert.match(all, /\nTokens\n- Harness architecture v2 design gaps and the 6 it started: 98\.1 M of 110 M, 89 % of the cap\.\n/);
  assert.doesNotMatch(all, /meter/, 'an unticked row is not in the text');
  assert.doesNotMatch(all, /Running/, 'a section with no ticked row is left out');
  const some = X.textOf(p, { 0: { 0: false }, 3: { 1: true } });
  assert.doesNotMatch(some, /Needs a person/);
  assert.match(some, /- Your plan\u2019s meter: The plan\u2019s meter: not known/, 'a row he ticks is copied as it stands');
});

test('data that does not add up, or nothing read, is drawn plainly', () => {
  assert.equal(X.html(null), null);
  assert.equal(X.html({ statements: [st('x')] }), null);
  const short = { statements: [...LIST.statements.slice(0, 5)] };
  assert.equal(X.html(short), null);
  const nk = { statements: [st('Put together from the records: not known', 'not known'), ...['Needs a person', 'Reported and not picked up', 'Running', 'Tokens'].map((n) => st(n + ': not known', 'not known'))] };
  const h = X.html(nk);
  assert.match(h, /mk-nk/);
  assert.doesNotMatch(h, /<p class="none">None\.<\/p>/, 'not known is not drawn as none');
});

function fakeEl(ticks) {
  const node = (o = {}) => ({ textContent: '', listeners: {}, addEventListener(t, f) { this.listeners[t] = f; }, ...o });
  const state = node(), el = node();
  el.querySelector = (sel) => (sel === '[data-state]' ? state : null);
  el.querySelectorAll = () => ticks.map(([row, checked]) => ({ getAttribute: () => row, checked }));
  el.click = (b) => el.listeners.click({ target: { closest: () => b } });
  const button = (attr) => ({ hasAttribute: (a) => a === attr });
  return { el, state, button };
}
const settle = () => new Promise((r) => setTimeout(r, 0));

test('Copy as text and Save as a file take the ticked rows and say what happened', async () => {
  const w = load();
  const a = fakeEl([['0:0', false], ['1:0', true], ['3:0', true], ['3:1', false]]);
  const copied = [], saved = [];
  w.ScreenHandover.render(a.el, LIST, {}, { copy: (t) => { copied.push(t); return Promise.resolve(true); }, save: (t) => { saved.push(t); return true; } });
  a.el.click(a.button('data-copy'));
  await settle();
  assert.equal(copied.length, 1);
  assert.doesNotMatch(copied[0], /Needs a person/);
  assert.match(copied[0], /Reported and not picked up\n- Read the lost texts: Reported Mon 23:22/);
  assert.match(a.state.textContent, /Copied 2 rows as text/);
  a.el.click(a.button('data-save'));
  assert.equal(saved[0], copied[0]);
  assert.match(a.state.textContent, /Saved 2 rows as hand-over\.txt/);
});

test('a window with no clipboard or no download says so and claims nothing', async () => {
  const w = load();
  const a = fakeEl([['0:0', true]]);
  w.ScreenHandover.render(a.el, LIST, {}, { copy: () => Promise.resolve(false), save: () => false });
  a.el.click(a.button('data-copy'));
  await settle();
  assert.match(a.state.textContent, /Not copied: this window gave no access to the clipboard/);
  a.el.click(a.button('data-save'));
  assert.match(a.state.textContent, /Not saved: this window cannot download a file/);
  assert.doesNotMatch(a.state.textContent, /Saved \d|Copied \d/);
});

test('the slot is given to the frame', () => {
  load();
  assert.equal(typeof Screens.renderer('handover'), 'function');
});

// node --test glue/js/screen-find.test.mjs : the renderer of the screen Find a session (ts-S13; R-099), logic only.
// It draws the Rust screen's statements with their marks, keeps the query in a box, moves over the hits with the arrows,
// opens the one marked with Enter, asks the frame again for each change of the words, opens on `/`, and says plainly
// when nothing matched or nothing was read.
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
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-find.js'), 'utf8'), { window });
  return window;
}
const F = load().ScreenFind;

const st = (says, how = 'worked out', extra = {}) => ({ says, how, quote: false, record: how === 'not known' ? 'not known: not sent' : 'read in s.jsonl, line 2', ...extra });
const hit = (n, title) => [st(title, 'recorded', { about: { session: 's' + n, fact: 'starter', value: 'you' } }), st('reported', 'worked out'), st('“genetics” in its brief (for “genetcs”)')];
const found = (n) => ({ statements: [st('The ' + n + ' closest of 9 sessions'), ...Array.from({ length: n }, (_, i) => hit(i + 1, 'Job ' + (i + 1))).flat(),
  st('Searched: titles, first messages, last reports. Close spellings count.')] });

test('each hit shows its title, its word and why it matched, each with its mark, and the box holds the query', () => {
  const h = F.html(found(2), 'lost genetcs texts', 0);
  assert.match(h, /<input type="text" data-q value="lost genetcs texts"/);
  assert.deepEqual([...h.matchAll(/data-open="tree" data-session="(s\d)"/g)].map((m) => m[1]), ['s1', 's2']);
  assert.match(h, /<span class="t"><span class="st mk-rec"[^>]*>Job 1/);
  assert.match(h, /<small><span class="st mk-wo"[^>]*>“genetics” in its brief \(for “genetcs”\)/);
  assert.match(h, /The 2 closest of 9 sessions<\/span>\. <span class="st mk-wo"[^>]*>Searched: titles/);
  assert.match(h, /class="on" aria-selected="true"/);
});

test('a query that matches nothing says so, and no hit is drawn', () => {
  const none = { statements: [st('Of 9 sessions, none matches'), st('No session matches “quartz”: none has two of these words'), st('Searched: titles')] };
  const h = F.html(none, 'quartz');
  assert.match(h, /<p class="none"><span class="st mk-wo"[^>]*>No session matches “quartz”/);
  assert.doesNotMatch(h, /data-row/);
});

test('with nothing read the screen says it is not known', () => {
  const nk = { statements: [st('Sessions searched: not known', 'not known'), st('What was searched: not known', 'not known')] };
  const h = F.html(nk, '');
  assert.match(h, /<i class="q"[^>]*>\?<\/i> Sessions searched: not known/);
  assert.doesNotMatch(h, /data-row/);
});

test('statements that are not the screen’s shape are not drawn as hits', () => {
  assert.equal(F.html({ statements: [st('a'), st('b'), st('c'), st('d')] }, ''), null);
  assert.equal(F.html({ statements: [] }, ''), null);
  assert.equal(F.html(null, ''), null);
});

test('a hostile title and a hostile query are written as text', () => {
  const out = found(1);
  out.statements[1] = st('<img src=x onerror=1>', 'recorded', { about: { session: 's"1', fact: 'starter' } });
  const h = F.html(out, '"><script>');
  assert.doesNotMatch(h, /<img|<script>/);
  assert.match(h, /data-session="s&quot;1"/);
});

// a small page: the screen's element with its box, the events the screen sends
function page() {
  const events = [], listeners = { win: {}, el: {}, input: {} };
  const rows = [];
  const win = {
    Screens, CustomEvent: class { constructor(type, init) { this.type = type; this.detail = init && init.detail; } },
    document: { dispatchEvent: (e) => events.push(e) },
    KeyboardEvent: class { constructor(type, init) { this.type = type; this.key = init.key; } },
    dispatchEvent: (e) => events.push(e),
    addEventListener: (t, f) => { listeners.win[t] = f; }
  };
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-find.js'), 'utf8'), { window: win });
  const input = { value: '', focused: false, tagName: 'INPUT', addEventListener: (t, f) => { listeners.input[t] = f; }, focus() { this.focused = true; }, setSelectionRange() {} };
  const el = {
    hidden: false, _html: '', get innerHTML() { return this._html; }, set innerHTML(v) { this._html = v; rows.length = 0; (v.match(/data-row="\d+"/g) || []).forEach((_, i) => rows.push({ on: i === 0, classList: { toggle(c, on) { rows[i].on = on; } }, setAttribute() {} })); },
    addEventListener: (t, f) => { listeners.el[t] = f; },
    querySelector(sel) {
      if (sel === '.fd') return this._html.includes('class="fd"') ? {} : null;
      if (sel === '[data-q]') return input;
      const m = /\[data-row="(\d+)"\] \[data-open\]/.exec(sel);
      if (m) { const s = new RegExp('data-row="' + m[1] + '"[^>]*><button[^>]*data-session="([^"]*)"').exec(this._html); return s ? { getAttribute: (n) => (n === 'data-session' ? s[1] : null) } : null; }
      return null;
    },
    querySelectorAll: () => rows
  };
  return { win, el, input, events, listeners, rows };
}
const sent = (events) => events.map((e) => [e.type, e.detail]);

test('each change of the words asks the frame for the screen again with them', () => {
  const { win, el, input, events, listeners } = page();
  win.Screens.renderer('find')(el, found(1), { args: { query: 'lost' } });
  assert.equal(input.focused, true, 'the box has the focus after each drawing');
  input.value = 'lost genetcs';
  listeners.input.input();
  assert.equal(JSON.stringify(sent(events)), JSON.stringify([['screens:open', { screen: 'find', args: { query: 'lost genetcs' } }]]));
  input.value = 'lost';
  listeners.input.input();
  assert.equal(events.length, 1, 'the words the screen already shows send nothing');
});

test('the arrows move over the hits and Enter opens the one marked with its session named', () => {
  const { win, el, events, listeners, rows } = page();
  win.Screens.renderer('find')(el, found(3), { args: { query: 'x' } });
  const key = (k) => { let stopped = false; listeners.input.keydown({ key: k, preventDefault() { stopped = true; } }); return stopped; };
  assert.equal(key('ArrowDown'), true);
  assert.equal(key('ArrowDown'), true);
  assert.equal(key('ArrowDown'), true);
  assert.deepEqual(rows.map((r) => r.on), [false, false, true], 'the mark stops at the last hit');
  assert.equal(key('ArrowUp'), true);
  key('Enter');
  assert.equal(JSON.stringify(sent(events)), JSON.stringify([['screens:open', { screen: 'tree', args: { session: 's2' } }]]));
});

test('Enter with no hit opens nothing', () => {
  const { win, el, events, listeners } = page();
  win.Screens.renderer('find')(el, { statements: [st('Of 9 sessions, none matches'), st('No session matches'), st('Searched')] }, { args: { query: 'q' } });
  listeners.input.keydown({ key: 'Enter', preventDefault() {} });
  assert.equal(events.length, 0);
});

test('Esc in the box goes to the frame, which goes back', () => {
  const { win, el, events, listeners } = page();
  win.Screens.renderer('find')(el, found(1), {});
  listeners.input.keydown({ key: 'Escape', preventDefault() {} });
  assert.equal(JSON.stringify(events.map((e) => [e.type, e.key])), JSON.stringify([['keydown', 'Escape']]));
});

test('a click on a hit opens its session', () => {
  const { win, el, events, listeners } = page();
  win.Screens.renderer('find')(el, found(1), {});
  const t = { closest: (sel) => (sel === '[data-open]' ? { getAttribute: (n) => ({ 'data-open': 'tree', 'data-session': 's1' })[n] } : null) };
  listeners.el.click({ target: t });
  assert.equal(JSON.stringify(sent(events)), JSON.stringify([['screens:open', { screen: 'tree', args: { session: 's1' } }]]));
});

test('/ opens Find from any screen but a text box; on the screen it moves to the box', () => {
  const { win, el, input, events, listeners } = page();
  const key = (o) => { let stopped = false; listeners.win.keydown({ key: '/', stopImmediatePropagation() { stopped = true; }, preventDefault() {}, ...o }); return stopped; };
  assert.equal(key({}), true);
  assert.equal(JSON.stringify(sent(events)), JSON.stringify([['screens:open', { screen: 'find', args: {} }]]));
  assert.equal(key({ target: { tagName: 'INPUT' } }), false, 'a text box keeps its slash');
  assert.equal(key({ ctrlKey: true }), false);
  win.Screens.renderer('find')(el, found(1), {});
  input.focused = false;
  assert.equal(key({}), true);
  assert.equal(input.focused, true);
  assert.equal(events.length, 1, 'on the screen the slash opens nothing new');
});

test('Ctrl+K opens Find too, also from a text box; on the screen it moves to the box', () => {
  const { win, el, input, events, listeners } = page();
  const key = (o) => { let stopped = false; listeners.win.keydown({ key: 'k', ctrlKey: true, stopImmediatePropagation() { stopped = true; }, preventDefault() {}, ...o }); return stopped; };
  assert.equal(key({}), true);
  assert.equal(JSON.stringify(sent(events)), JSON.stringify([['screens:open', { screen: 'find', args: {} }]]));
  assert.equal(key({ altKey: true }), false);
  assert.equal(key({ ctrlKey: false }), false, 'a bare k is a letter');
  win.Screens.renderer('find')(el, found(1), {});
  input.focused = false;
  assert.equal(key({ target: { tagName: 'INPUT' } }), true);
  assert.equal(input.focused, true);
});

test('the frame knows the screen: it is built, its renderer is the slot and a new query is not a new place', () => {
  assert.ok(Screens.BUILT.includes('find'));
  assert.equal(typeof load().Screens.renderer('find'), 'function');
  const shown = [];
  const r = Screens.router({ place: () => null, restore() {}, show: (e) => shown.push(JSON.stringify(e.args)), address() {} });
  r.open('find', {}); r.open('find', { query: 'lo' }); r.open('find', { query: 'lost' });
  assert.equal(r.depth(), 2, 'Now and Find: Esc leaves the screen at once');
  assert.deepEqual(shown, ['{}', '{"query":"lo"}', '{"query":"lost"}']);
  assert.equal(r.back(), true);
  assert.equal(r.at().screen, 'now');
});

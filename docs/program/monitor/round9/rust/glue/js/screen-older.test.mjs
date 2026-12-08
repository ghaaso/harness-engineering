// node --test glue/js/screen-older.test.mjs : the renderer of the screen Older sessions (ts-S15; R-101, R-103), logic only.
// It draws the Rust screen's statements with their marks, shows six rows and opens the rest from "N more", opens a row's
// sessions with the session named, closes on the key O, and with no list says not known.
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
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-older.js'), 'utf8'), { window });
  return window;
}
const O = load().ScreenOlder;

const st = (says, how = 'recorded', extra = {}) => ({ says, how, quote: false, record: how === 'not known' ? 'not known: not sent' : 'recorded in o1.jsonl, line 1', ...extra });
const row = (n, title) => [st(title, 'recorded', { about: { session: 'o' + n, fact: 'starter', value: 'you' } }), st('last record Sat 5 Dec'), st('no session under it', 'worked out')];
const list = (n) => ({ statements: [st(n + ', newest record first', 'worked out'), ...Array.from({ length: n }, (_, i) => row(i + 1, 'Job ' + (i + 1))).flat(),
  st('78 more sessions of this project: who started them is not known to this reading', 'worked out')] });

test('each older session is a row with its title, its last record and what is under it, each with its mark', () => {
  const h = O.html(list(2));
  assert.match(h, /Older, started by you <span class="n"><span class="st mk-wo"[^>]*>2, newest record first/);
  assert.equal([...h.matchAll(/data-open="tree" data-session="(o\d)"/g)].map((m) => m[1]).join(), 'o1,o2');
  assert.match(h, /<span class="t"><span class="st mk-rec"[^>]*>Job 1/);
  assert.match(h, /last record Sat 5 Dec/);
  assert.match(h, /<span class="st mk-wo"[^>]*>no session under it/);
  assert.match(h, /<p class="nk"><span class="st mk-wo"[^>]*>78 more sessions of this project/);
  assert.doesNotMatch(h, /data-more/, 'two rows need no "more"');
});

test('six rows show and the rest open from "N more"', () => {
  const out = list(26), h = O.html(out, false);
  assert.equal([...h.matchAll(/data-row="/g)].length, 6);
  assert.match(h, /<span>20 more<\/span>/);
  assert.equal([...O.html(out, true).matchAll(/data-row="/g)].length, 26);
  assert.doesNotMatch(O.html(out, true), /data-more/);
});

test('with no list sent the screen says it is not known and has no row', () => {
  const none = { statements: [st('Older sessions: not known', 'not known'), st('Sessions whose starter is not known: not known', 'not known')] };
  const h = O.html(none);
  assert.match(h, /<i class="q"[^>]*>\?<\/i> Older sessions: not known/);
  assert.match(h, /Sessions whose starter is not known: not known/);
  assert.doesNotMatch(h, /data-row/);
});

test('statements that are not the screen’s shape are not drawn as rows', () => {
  assert.equal(O.html({ statements: [st('a'), st('b'), st('c')] }), null);
  assert.equal(O.html({ statements: [] }), null);
  assert.equal(O.html(null), null);
});

test('a hostile title is written as text', () => {
  const out = list(1);
  out.statements[1] = st('<img src=x onerror=1>', 'recorded', { about: { session: 'o"1', fact: 'starter' } });
  const h = O.html(out);
  assert.doesNotMatch(h, /<img/);
  assert.match(h, /data-session="o&quot;1"/);
});

// a small page: an element that holds the screen, click and key events, the document that gets screens:open
function page() {
  const events = [];
  const listeners = { win: {}, el: {} };
  const win = {
    Screens, CustomEvent: class { constructor(type, init) { this.type = type; this.detail = init && init.detail; } },
    KeyboardEvent: class { constructor(type, init) { this.type = type; this.key = init.key; } },
    document: { dispatchEvent: (e) => events.push(e) },
    addEventListener: (t, f) => { listeners.win[t] = f; },
    dispatchEvent: (e) => events.push(e)
  };
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-older.js'), 'utf8'), { window: win });
  const el = { hidden: false, innerHTML: '', addEventListener: (t, f) => { listeners.el[t] = f; },
    querySelector(sel) { return sel === '.ol' && this.innerHTML.includes('class="ol"') ? {} : null; } };
  return { win, el, events, listeners };
}
const target = (attrs) => ({ closest: (sel) => (sel.split(',').some((s) => Object.keys(attrs).some((k) => s.includes(k))) ? { getAttribute: (n) => attrs[n] ?? null } : null) });

test('a row opens its sessions with the session named; "N more" opens the rest', () => {
  const { win, el, events, listeners } = page();
  win.Screens.renderer('older')(el, list(8), {});
  assert.equal((el.innerHTML.match(/data-row="/g) || []).length, 6);
  const t = { closest: (sel) => (sel === '[data-more]' ? null : sel === '[data-open]' ? { getAttribute: (n) => ({ 'data-open': 'tree', 'data-session': 'o3' })[n] } : null) };
  listeners.el.click({ target: t, stopPropagation() {} });
  assert.equal(JSON.stringify(events.map((e) => [e.type, e.detail])), JSON.stringify([['screens:open', { screen: 'tree', args: { session: 'o3' } }]]));
  const more = { closest: (sel) => (sel === '[data-more]' ? {} : null) };
  listeners.el.click({ target: more, stopPropagation() {} });
  assert.equal((el.innerHTML.match(/data-row="/g) || []).length, 8);
});

test('O on the screen sends Esc, the frame’s way back; elsewhere or typing it does nothing', () => {
  const { win, el, events, listeners } = page();
  win.Screens.renderer('older')(el, list(1), {});
  const key = (o) => { let stopped = false; const r = listeners.win.keydown({ key: 'O', stopImmediatePropagation() { stopped = true; }, preventDefault() {}, ...o }); return { r, stopped }; };
  assert.equal(key({}).stopped, true);
  assert.equal(JSON.stringify(events.map((e) => [e.type, e.key])), JSON.stringify([['keydown', 'Escape']]));
  assert.equal(key({ key: 'o', target: { tagName: 'INPUT' } }).stopped, false, 'a text box keeps its o');
  assert.equal(key({ ctrlKey: true }).stopped, false);
  assert.equal(key({ key: 'x' }).stopped, false);
  el.hidden = true;
  assert.equal(key({}).stopped, false, 'a hidden screen takes no key');
  el.hidden = false; el.innerHTML = '<p>another screen</p>';
  assert.equal(key({}).stopped, false, 'another screen on show takes no key');
  assert.equal(events.length, 1);
});

test('the frame knows the screen: it is built and its renderer is the slot', () => {
  assert.ok(Screens.BUILT.includes('older'));
  const w = load();
  assert.equal(typeof w.Screens.renderer('older'), 'function');
});

test('the page wires O to open the screen from Now and leaves a text box its o', () => {
  const g = fs.readFileSync(path.join(HERE, 'glue.js'), 'utf8');
  const at = g.indexOf("e.key === 'o' || e.key === 'O'");
  assert.ok(at > 0, 'glue.js answers O');
  const line = g.slice(g.lastIndexOf('\n', at), g.indexOf('\n', at));
  assert.match(line, /!typing/);
  assert.match(line, /screen: 'older'/);
});

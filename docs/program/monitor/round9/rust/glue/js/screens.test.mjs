// node --test glue/js/screens.test.mjs : the frame of the screens (ts-S6; R-090, R-093), logic only. Each head button
// opens its screen and Esc goes back with the place kept; the address names the screen and the place; the head, the
// footer of marks and the sheet of keys say what the pictures say; each screen has its served slot.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
const Screens = createRequire(import.meta.url)('./screens.js');
const HERE = path.dirname(fileURLToPath(import.meta.url));

// a page with a place per screen: the picture's scroll on Now, the screen's scroll elsewhere
function page() {
  const p = { on: 'now', places: { now: { y: 0, x: 0 } }, shown: [], address: '', restored: [] };
  p.io = {
    place: (s) => ({ ...(p.places[s] || {}) }),
    restore: (s, place) => { p.restored.push([s, place]); if (place) p.places[s] = { ...place }; },
    show: (e) => { p.on = e.screen; p.shown.push(e.screen); },
    address: (part) => { p.address = part; }
  };
  p.r = Screens.router(p.io);
  return p;
}

test('each head button opens its screen and Esc goes back to Now at the place he left', () => {
  for (const b of [...Screens.HEAD, ...Screens.END].filter((b) => b.screen !== 'now')) {
    const p = page();
    p.places.now = { y: 420, x: 16 };
    p.r.open(b.screen);
    assert.equal(p.on, b.screen);
    assert.equal(p.address, 'screen=' + b.screen);
    p.places.now = { y: 0, x: 0 };          // the stage scrolled away behind the screen
    assert.equal(p.r.back(), true);
    assert.equal(p.on, 'now');
    assert.deepEqual(p.places.now, { y: 420, x: 16 }, b.screen + ': the place on Now is kept');
    assert.equal(p.address, '');
    assert.equal(p.r.back(), false, 'on Now Esc is the picture\'s own');
  }
});

test('a screen opened from a screen keeps the first one\'s place; Now from the head empties the way back', () => {
  const p = page();
  p.r.open('away');
  p.places.away = { sy: 300 };
  p.r.open('session', { session: 'a1' });
  assert.equal(p.address, 'screen=session&s=a1');
  p.places.away = { sy: 0 };
  p.r.back();
  assert.equal(p.on, 'away');
  assert.deepEqual(p.places.away, { sy: 300 });
  assert.equal(p.address, 'screen=away&sy=300');
  p.r.open('tokens');
  p.r.open('now');
  assert.equal(p.r.depth(), 1);
  assert.equal(p.on, 'now');
  assert.equal(p.r.open('now').screen, 'now', 'Now again changes nothing');
  assert.throws(() => p.r.open('history'), /no screen is named/);
});

test('the address names the screen, its arguments and the place, and reads back', () => {
  const p = page();
  p.r.open('find', { query: 'lost genetcs texts' });
  p.places.find = { sy: 128.4 };
  p.r.moved();
  assert.equal(p.address, 'screen=find&q=lost%20genetcs%20texts&sy=128');
  const back = Screens.parse('#page=now&level=0&' + p.address + '&y=10&x=0');
  assert.deepEqual(back, { screen: 'find', args: { query: 'lost genetcs texts' }, place: { sy: 128 } });
  assert.deepEqual(Screens.parse('#page=now&level=2&open=UX&y=10'), { screen: 'now', args: {}, place: null });
  assert.equal(Screens.parse('screen=nowhere').screen, 'now', 'a name no screen has is Now');
  assert.equal(Screens.format({ screen: 'now', args: { session: 'x' }, place: { sy: 3 } }), '');
  assert.equal(Screens.format({ screen: 'now', args: {}, place: null }), '');
  // the page opened at that address shows the screen at the place, over Now
  const q = page();
  q.r.start('#page=now&level=0&screen=session&s=a1&sy=240');
  assert.equal(q.on, 'session');
  assert.deepEqual(q.restored.at(-1), ['session', { sy: 240 }]);
  assert.equal(q.address, 'screen=session&s=a1&sy=240');
  assert.equal(q.r.back(), true);
  assert.equal(q.on, 'now');
});

test('the keys of the frame: ? opens the sheet, Esc closes it first, then goes back; typing is the text box\'s', () => {
  const k = (key, o) => Screens.keyAction(key, { typing: false, keysOpen: false, depth: 1, ...o });
  assert.equal(k('?'), 'keys');
  assert.equal(k('?', { keysOpen: true }), 'closeKeys');
  assert.equal(k('Escape', { keysOpen: true, depth: 2 }), 'closeKeys');
  assert.equal(k('Escape', { depth: 2 }), 'back');
  assert.equal(k('Escape'), '', 'on Now Esc is the picture\'s');
  assert.equal(k('?', { typing: true }), '');
  assert.equal(k('n', { depth: 2 }), '');
});

test('the head: the pictures\' buttons, the one on show pressed, the count of the stretch with its mark', () => {
  const known = Screens.headHtml('away', [{ says: '5', how: 'recorded', quote: false, record: 'recorded in a.jsonl, line 4' }]);
  const labels = [...known.nav.matchAll(/data-screen="(\w+)"/g)].map((m) => m[1]);
  assert.deepEqual(labels, ['now', 'away', 'refused', 'tokens']);
  assert.match(known.end, /data-screen="handover"[^>]*>Hand over</);
  assert.match(known.nav, /data-screen="away" aria-pressed="true">While you were away <span class="cnt mk-rec"[^>]*>5</);
  assert.match(known.nav, /data-screen="now" aria-pressed="false"/);
  const unknown = Screens.headHtml('now', [{ says: 'While you were away: not known', how: 'not known', record: 'not known: not sent' }]);
  assert.match(unknown.nav, /While you were away <span class="cnt mk-nk" title="not known: not sent">\?</);
  assert.match(Screens.headHtml('now', null).nav, /class="cnt mk-nk"[^>]*>\?</, 'no head read: not known, never 0');
});

test('the footer of marks and the sheet of keys say what the pictures say', () => {
  const f = Screens.marksHtml();
  for (const w of ['read in a record', 'worked out by a named rule', 'not known', 'a session’s own words']) assert.ok(f.includes(w), w);
  assert.match(f, /data-keys[^>]*><kbd>\?<\/kbd> keys/);
  const k = Screens.keysHtml();
  for (const key of ['?', 'Esc', '/', 'n, p', 'O', 'Tab']) assert.ok(k.includes('<kbd>' + key + '</kbd>'), key);
});

test('a screen with no renderer of its own draws every statement with its mark', () => {
  const out = { screen: 'tokens', statements: [
    { says: '98.1 M of 110 M', how: 'recorded', quote: false, record: 'recorded in a.jsonl, line 2' },
    { says: '89 % of their cap', how: 'worked out', quote: false, record: 'worked out by the rule "x"' },
    { says: 'The plan’s meter: not known', how: 'not known', quote: false, record: 'not known: not sent' },
    { says: '“Under your 110 M cap”', how: 'recorded', quote: true, record: 'recorded in b.jsonl, line 9' }
  ] };
  const h = Screens.plainHtml('tokens', out);
  assert.match(h, /<h2>Tokens<\/h2>/);
  assert.equal((h.match(/<li>/g) || []).length, 4);
  assert.match(h, /class="st mk-rec"[^>]*>98\.1 M of 110 M/);
  assert.match(h, /class="st mk-wo"[^>]*>89 % of their cap/);
  assert.match(h, /class="st mk-nk"[^>]*><i class="q" aria-hidden="true">\?<\/i> The plan/);
  assert.match(h, /class="st mk-q"/);
  assert.match(Screens.plainHtml('away', { statements: [] }), /mk-nk[^>]*>.*What this screen says: not known/);
  assert.match(Screens.plainHtml('away', { statements: [], error: 'the data could not be read' }), /class="serr">the data could not be read/);
});

test('every screen has its slot script, served and naming its own screen', () => {
  const app = fs.readFileSync(path.join(HERE, '../../crates/server/src/app.rs'), 'utf8');
  const html = fs.readFileSync(path.join(HERE, '../../app/src-tauri/front/index.html'), 'utf8');
  assert.ok(app.includes('"screens.js"') && html.includes('src="/wasm/screens.js"'), 'screens.js served and loaded');
  for (const name of Screens.NAMES) {
    const file = 'screen-' + name + '.js', p = path.join(HERE, file);
    assert.ok(fs.existsSync(p), file);
    const calls = [];
    vm.runInNewContext(fs.readFileSync(p, 'utf8'), { window: { Screens: { slot: (n, fn) => calls.push([n, fn]) } } });
    assert.deepEqual(calls.map((c) => c[0]), [name], file + ' names its screen');
    assert.ok(app.includes('"' + file + '"'), file + ' is in the served list');
    assert.ok(html.includes('src="/wasm/' + file + '"'), file + ' is loaded by the page');
  }
  assert.throws(() => Screens.slot('history', null), /no screen is named/);
  Screens.slot('away', null);
  assert.equal(Screens.renderer('away'), null, 'an empty slot: the plain renderer draws it');
});

test('every control that sends screens:open opens its screen or says it is not built; none does nothing (R-094)', () => {
  const now = fs.readFileSync(path.join(HERE, 'screen-now.js'), 'utf8');
  for (const t of ['question', 'tree', 'away', 'older']) assert.ok(now.includes("'" + t + "'") || now.includes('data-open="' + t + '"'), 'screen-now.js sends ' + t);
  const html = fs.readFileSync(path.join(HERE, '../../app/src-tauri/front/index.html'), 'utf8');
  assert.ok(html.includes("addEventListener('screens:open'"), 'the page listens for screens:open');
  assert.ok(html.includes('Screens.answer(SCR, ev.detail)'), 'and answers it through the frame');
  assert.ok(html.includes('id="scrnote"'));
  for (const name of Screens.NAMES) {
    const p = page(), before = p.r.depth();
    const a = Screens.answer(p.r, { screen: name, args: name === 'session' ? { session: 'a1' } : {} });
    if (Screens.BUILT.includes(name)) {
      assert.equal(a.opened, true, name);
      assert.equal(p.on, name === 'now' ? 'now' : name, name + ' opens');
      assert.equal(a.message, '');
    } else {
      assert.equal(a.opened, false, name);
      assert.match(a.message, /is not built yet/, name + ' says so');
      assert.ok(a.message.includes(Screens.TITLES[name]), 'names the screen');
      assert.equal(p.r.depth(), before, name + ' does nothing else');
      assert.equal(p.on, 'now');
    }
  }
  for (const name of ['away', 'handover']) assert.ok(Screens.BUILT.includes(name), name + ' is built (ts-S11)');
  for (const name of ['older', 'tree', 'refused', 'tokens', 'find']) assert.ok(Screens.BUILT.includes(name), name + ' is built');
  assert.equal(Screens.answer(page().r, { screen: 'nowhere' }).opened, false);
  assert.match(Screens.answer(page().r, null).message, /cannot open anything/);
});

// ts-W1: a screen opened by its link (typed, or reloaded) is read before the data arrives; when the data arrives it is drawn
// again, once, with the data, as it is when opened by the page's own controls. Nothing is redrawn when the data was there.
test('a link read before the data arrives draws the screen again when the data arrives', () => {
  const p = page();
  const data = { in: false }; const drawn = [];
  p.io.show = (e) => { p.on = e.screen; drawn.push([e.screen, data.in]); };
  p.r = Screens.router(p.io);
  p.r.start('#screen=tree&s=abcd1234&sy=40', false);
  assert.deepEqual(drawn, [['tree', false]], 'read once before the data');
  data.in = true;
  assert.equal(p.r.arrived(), true);
  assert.deepEqual(drawn[1], ['tree', true], 'drawn again with the data');
  assert.equal(p.r.at().args.session, 'abcd1234', 'the arguments of the link are kept');
  assert.equal(p.r.arrived(), false, 'once only: later data does not reset the screen');
});

test('a link read after the data, Now, or a screen opened since needs no second draw', () => {
  const a = page(); a.r.start('#screen=tokens', true); assert.equal(a.r.arrived(), false);
  const b = page(); b.r.start('', false); assert.equal(b.r.arrived(), false);
  const c = page(); c.r.start('#screen=tokens', false); c.r.open('find'); assert.equal(c.r.arrived(), false);
  const d = page(); d.r.start('#screen=tokens', false); d.r.back(); assert.equal(d.r.arrived(), false);
});

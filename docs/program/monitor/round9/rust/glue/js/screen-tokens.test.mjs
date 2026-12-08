// node --test glue/js/screen-tokens.test.mjs : the renderer of the screen Tokens (ts-S12; R-098, R-103), logic only.
// It reads the meter and the trees by the counts the statements give, draws a bar only where tokens and a cap quoted from
// a record are both known, draws what is not known as not known with no bar, and opens a tree without a cap on a click.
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

const window = { Screens };
vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-tokens.js'), 'utf8'), { window });
const X = window.ScreenTokens;

const st = (says, how = 'recorded', extra = {}) => ({ says, how, quote: false, record: how === 'not known' ? 'not known: not sent' : 'recorded in t1.jsonl, line 3', ...extra });
const nk = (w) => st(w + ': not known', 'not known');
const FULL = { statements: [
  st('Harness architecture v2 design gaps and its sessions have used 89 % of their cap', 'worked out'), st('141.4 M tokens in the last 24 hours', 'worked out'),
  st('Your plan\'s meter, read by a session at 02:55'), st('2 windows', 'worked out'),
  st('Five-hour'), st('71 %'), st('resets 04:10'), st('Week'), st('70 %'), st('resets Thu 11:00'),
  nk('Whether the tool can read the meter itself'),
  st('Harness architecture v2 design gaps'), st('98.1 M', 'worked out'), st('89 % of its 110.0 M cap, \u201cunder your 110 M cap\u201d', 'worked out'), st('2 sessions it started, the fullest is at 75 % of its cap', 'worked out'),
  st('Get and store the lost genetics'), st('24.0 M', 'worked out'), st('75 % of its 32.0 M cap, \u201cunder your 32 M cap\u201d', 'worked out'),
  st('Read the lost texts'), st('4.5 M', 'worked out'), st('38 % of its 12.0 M cap, \u201cunder your 12 M cap\u201d', 'worked out'),
  st('Session tool Rust migration orchestration'), st('20.1 M', 'worked out'), st('No cap in its records', 'not known'), st('1 session it started, the fullest is at 53 % of its cap', 'worked out'),
  st('Build the reader'), st('6.0 M', 'worked out'), st('53 % of its 11.4 M cap, \u201cunder your 11.4 M cap\u201d', 'worked out')
] };

test('the meter and each tree are read by the counts the statements give', () => {
  const p = X.parts(FULL);
  assert.ok(p);
  assert.equal(p.windows.length, 2);
  assert.equal(p.trees.length, 2);
  assert.equal(p.trees[0].kids.length, 2);
  assert.equal(p.trees[1].kids.length, 1);
  assert.equal(X.lead(st('It started no session')), 0);
  assert.equal(X.lead(st('5 sessions it started')), 5);
  assert.equal(X.parts({ statements: FULL.statements.slice(0, -1) }), null, 'a list that does not add up is the frame’s plain renderer');
});

test('a cap is read only from the words a record states, with its quote', () => {
  const c = X.capOf(st('89 % of its 110.0 M cap, \u201cunder your 110 M cap\u201d'));
  assert.deepEqual({ ...c }, { tokens: 110e6, size: '110.0 M', quote: 'under your 110 M cap' });
  assert.equal(X.capOf(st('No cap in its records', 'not known')), null);
  assert.equal(X.capOf(st('Its cap: not known', 'not known')), null);
  assert.equal(X.capOf(st('Cap 12.0 M, \u201ctoken limit 12 M\u201d')).tokens, 12e6);
  assert.equal(X.tokensOf('98.1 M'), 98.1e6);
  assert.equal(X.tokensOf('Its tokens: not known'), null);
});

test('tokens against a cap are a bar with the share and the numbers; the full tree is marked', () => {
  const h = X.html(FULL);
  assert.match(h, /<h1><span class="st mk-wo"[^>]*>Harness architecture v2 design gaps and its sessions have used 89 %/);
  assert.match(h, /141\.4 M tokens in the last 24 hours/);
  assert.match(h, /class="bar full" role="img" aria-label="89 % of its cap"><i style="width:89%"/);
  assert.match(h, /<b>98\.1<\/b> of 110\.0 M/);
  assert.match(h, /class="bar" role="img" aria-label="75 % of its cap"><i style="width:75%"/);
  assert.match(h, /under your 110 M cap/, 'the cap is shown in the record\'s words');
});

test('the meter is drawn with its time and its windows, and says the tool does not know if it can read it', () => {
  const h = X.html(FULL);
  assert.match(h, /<h2><span class="st mk-rec"[^>]*>Your plan's meter, read by a session at 02:55/);
  assert.match(h, /aria-label="71 % used"><i style="width:71%"/);
  assert.match(h, /<b>71 %<\/b> \u00b7 <span class="st mk-rec"[^>]*>resets 04:10/);
  assert.match(h, /<i class="q"[^>]*>\?<\/i> Whether the tool can read the meter itself: not known/);
});

test('a tree with no cap in its records has no bar and its sessions are behind a button', () => {
  const h = X.html(FULL);
  const second = h.slice(h.indexOf('Session tool Rust migration'));
  assert.match(second, /<i class="q"[^>]*>\?<\/i> No cap in its records/);
  assert.match(second, /<button type="button" class="more" data-more="1" aria-expanded="false">[^]*1 session it started, the fullest is at 53 % of its cap[^]*<div class="kids" data-kids="1" hidden>/);
  assert.match(h, /<div class="kids" data-kids="0">/, 'a tree with a cap is open');
});

test('with every source removed the screen says not known and draws no bar', () => {
  const gone = { statements: [nk('Tokens against caps'), nk('Tokens in the last 24 hours'), nk('Your plan\'s meter'), nk('Windows of the meter'), nk('Whether the tool can read the meter itself')] };
  const h = X.html(gone);
  assert.ok(h);
  assert.doesNotMatch(h, /class="bar|<button/);
  assert.equal([...h.matchAll(/class="st mk-nk"/g)].length, 5);
  assert.equal(X.html(null), null);
  assert.equal(X.html({ statements: [] }), null);
  const el = { innerHTML: '' };
  X.render(el, { statements: [], error: 'the data could not be read' }, { args: {} });
  assert.match(el.innerHTML, /What this screen says: not known/);
});

test('tokens that are not known are not drawn as a bar even where the cap is', () => {
  const l = FULL.statements.map((s) => ({ ...s }));
  l[12] = nk('Its tokens');
  const h = X.html({ statements: l });
  assert.doesNotMatch(h, /aria-label="89 % of its cap"/);
  assert.match(h, /Its tokens: not known/);
});

test('every text is escaped', () => {
  const l = FULL.statements.map((s) => ({ ...s }));
  l[11].says = '<img src=x onerror=alert(1)> & "q"'; l[15].says = '"><script>x</script>';
  const h = X.html({ statements: l });
  assert.doesNotMatch(h, /<img|<script/);
  assert.match(h, /&lt;img src=x onerror=alert\(1\)&gt; &amp; &quot;q&quot;/);
});

test('the sessions of a tree without a cap open on a click, drawn twice listened to once', () => {
  const node = (o = {}) => ({ attrs: {}, getAttribute(a) { return this.attrs[a]; }, setAttribute(a, v) { this.attrs[a] = v; }, removeAttribute(a) { delete this.attrs[a]; }, ...o });
  const kids = node({ attrs: { hidden: '' } }), more = node({ attrs: { 'data-more': '1', 'aria-expanded': 'false' } });
  const el = { innerHTML: '', listeners: [], addEventListener(t, f) { this.listeners.push(f); }, querySelector: (s) => (s === '[data-kids="1"]' ? kids : null) };
  X.render(el, FULL, {});
  X.render(el, FULL, {});
  assert.equal(el.listeners.length, 1);
  el.listeners[0]({ target: { closest: () => more } });
  assert.equal(more.attrs['aria-expanded'], 'true');
  assert.equal('hidden' in kids.attrs, false);
  el.listeners[0]({ target: { closest: () => more } });
  assert.equal('hidden' in kids.attrs, true);
});

test('the slot is given to the frame under its own name', () => {
  const calls = [];
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-tokens.js'), 'utf8'), { window: { Screens: { slot: (n, fn) => calls.push([n, typeof fn]) } } });
  assert.deepEqual(calls, [['tokens', 'function']]);
});

// node --test glue/js/screen-session.test.mjs : the renderer of the screen One session (ts-S10; R-095, R-096, R-102), logic only.
// It draws the Rust screen's statements with their marks, reads each list by the count its head gives, draws what is
// not known as not known, and says why "Open in the app" cannot act.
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
vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-session.js'), 'utf8'), { window });
const X = window.ScreenSession;

const st = (says, how = 'recorded', extra = {}) => ({ says, how, quote: false, record: how === 'not known' ? 'not known: not sent' : 'recorded in p1.jsonl, line 60', ...extra });
const nk = (w) => st(w + ': not known', 'not known');
// what picture::screens::session says on the planted session, as the glue lists it
const FULL = { statements: [
  st('Kit build coordinator', 'recorded'), nk('Status'), st('Started by you', 'worked out'), st('analyse'),
  st('Reported 05:16, 30 min before this was read', 'worked out'), st('“Nothing committed.”', 'recorded', { quote: true }),
  st('2 earlier reports', 'worked out'), st('“Collected 12 texts.”', 'recorded', { quote: true }), st('“Read the store.”', 'recorded', { quote: true }),
  st('2 files', 'worked out'), st('notes/STATE.md (Write, 3 calls)'), st('notes/INDEX.md (Edit, 1 call)'),
  st('Files made by commands or downloads are not tracked: not known', 'not known'),
  st('None found'), st('1 check run', 'worked out'), st('cargo test: passed'),
  st('24.0 M', 'worked out'), st('Itself 21.4 M, its helpers 2.6 M', 'worked out'), st('75 % of its 32.0 M cap, “token limit 32 M”', 'worked out'),
  st('2 helpers, all finished', 'worked out'),
  st('collect: process design texts'), st('sonnet'), st('7 min', 'worked out'), st('1.2 M'),
  st('collect: plant operation texts'), st('sonnet'), st('8 min', 'worked out'), st('1.4 M'),
  st('1 refused call', 'worked out'), st('Refused by tier: the model does not fit the kind. It passed 12 s later: started again as collect:', 'worked out'),
  st('3 steps of its plan', 'worked out'),
  st('in progress'), st('Read the repository table'), st('not started'), st('Log repositories'), st('done'), st('Update the index'),
  st('It reported with 2 of 3 steps not done: its plan was not closed', 'worked out')
] };

test('each list is read by the count its head gives', () => {
  const p = X.parts(FULL);
  assert.ok(p);
  assert.equal(p.earlier.length, 2);
  assert.equal(p.files.length, 2);
  assert.equal(p.commits.length, 0);
  assert.equal(p.checks.length, 1);
  assert.equal(p.helpers.length, 2);
  assert.equal(p.helpers[1].length, 4);
  assert.equal(p.refusals.length, 1);
  assert.equal(p.plan.length, 3);
  assert.equal(X.count(st('None found')), 0);
  assert.equal(X.count(st('3 files', 'not known')), 0, 'a head that is not known counts nothing');
  assert.equal(X.parts({ statements: FULL.statements.slice(0, -1) }), null, 'a list that does not add up is the frame’s plain renderer');
});

test('the report, the files, the helpers by label and the refusals are drawn, each with its mark', () => {
  const h = X.html(FULL);
  assert.match(h, /<h1><span class="st mk-rec"[^>]*>Kit build coordinator/);
  assert.match(h, /<blockquote><span class="st mk-q"[^>]*>“Nothing committed\.”/);
  assert.match(h, /Started by you/);
  assert.match(h, /data-earlier[^>]*>2 earlier reports/);
  assert.match(h, /<li><span class="st mk-rec"[^>]*>notes\/STATE\.md \(Write, 3 calls\)/);
  assert.match(h, /<td><span class="st mk-rec"[^>]*>collect: plant operation texts<\/span><\/td><td><span class="st mk-rec"[^>]*>sonnet<\/span><\/td><td><span class="st mk-wo"[^>]*>8 min/);
  assert.match(h, /<th>What it was started for<\/th><th>Model<\/th><th>Ran<\/th><th>Tokens<\/th>/);
  assert.match(h, /<ul class="refused"><li><span class="st mk-wo"[^>]*>Refused by tier: the model does not fit the kind\. It passed 12 s later/);
  assert.match(h, /None found/);
  assert.match(h, /cargo test: passed/);
});

test('the files commands made, the status and what is not known are drawn as not known', () => {
  const h = X.html(FULL);
  assert.match(h, /<span class="st mk-nk"[^>]*><i class="q"[^>]*>\?<\/i> Files made by commands or downloads are not tracked: not known/);
  assert.match(h, /<span class="st mk-nk"[^>]*><i class="q"[^>]*>\?<\/i> Status: not known/);
});

test('the tokens are a bar of the cap only where the cap says how much is used; the plan has its states', () => {
  const h = X.html(FULL);
  assert.match(h, /class="bar" role="img" aria-label="75 % of its cap"><i style="width:75%"/);
  assert.match(h, /Itself 21\.4 M, its helpers 2\.6 M/);
  assert.match(h, /\u25d0<\/span><span><span[^>]*>in progress<\/span> <span[^>]*>Read the repository table/);
  assert.match(h, /\u25cb<\/span>[^]*\u25cf<\/span><span><span[^>]*>done/);
  assert.match(h, /its plan was not closed/);
  const l = FULL.statements.map((s) => ({ ...s }));
  l[18] = st('No cap in its records', 'not known');
  const none = X.html({ statements: l });
  assert.doesNotMatch(none, /class="bar"/, 'no cap, no bar and no percentage');
  assert.match(none, /No cap in its records/);
});

test('with every source removed the screen says not known and draws no list', () => {
  const gone = { statements: [
    st('Kit build coordinator'), nk('Status'), nk('Started by'), nk('Kind of job'), nk('Its last report'), nk('Its report'), nk('Earlier reports'),
    nk('Files it wrote'), st('Files made by commands or downloads are not tracked: not known', 'not known'),
    nk('Commits'), nk('Tests and checks'), nk('Its tokens'), nk('Its tokens by who spent them'), nk('Its cap'),
    nk('Helpers'), nk('Refused calls'), nk('Its plan'), nk('Whether its plan was closed')] };
  const h = X.html(gone);
  assert.ok(h);
  assert.doesNotMatch(h, /<table|class="bar"|class="plan"|data-earlier|<ul/);
  assert.equal([...h.matchAll(/class="st mk-nk"/g)].length, 17, 'everything but the title');
  assert.equal(X.html(null), null);
  assert.equal(X.html({ statements: [] }), null);
  const el = { innerHTML: '' };
  X.render(el, { statements: [], error: 'the data could not be read' }, { args: {} });
  assert.match(el.innerHTML, /What this screen says: not known/);
});

test('every text is escaped', () => {
  const l = FULL.statements.map((s) => ({ ...s }));
  l[5].says = '<img src=x onerror=alert(1)> & "q"'; l[10].says = '"><script>x</script>';
  const h = X.html({ statements: l });
  assert.doesNotMatch(h, /<img|<script/);
  assert.match(h, /&lt;img src=x onerror=alert\(1\)&gt; &amp; &quot;q&quot;/);
});

test('"Open in the app" says why it cannot act and the earlier reports open on a click', () => {
  const node = (o = {}) => ({ innerHTML: '', attrs: { hidden: '' }, hasAttribute(a) { return a in this.attrs; }, removeAttribute(a) { delete this.attrs[a]; }, setAttribute(a, v) { this.attrs[a] = v; }, ...o });
  const why = node(), list = node();
  const el = { innerHTML: '', listeners: {}, addEventListener(t, f) { this.listeners[t] = f; }, querySelector: (s) => (s === '[data-why]' ? why : s === '[data-earlier-list]' ? list : null) };
  X.render(el, FULL, { args: { session: 'p1' } });
  const app = { hasAttribute: (a) => a === 'data-app' };
  el.listeners.click({ target: { closest: () => app } });
  assert.match(why.innerHTML, /Opening a session in the app is not connected/);
  const more = node({ attrs: {} }); more.hasAttribute = (a) => a === 'data-earlier';
  el.listeners.click({ target: { closest: () => more } });
  assert.equal(list.hasAttribute('hidden'), false);
  assert.equal(more.attrs['aria-expanded'], 'true');
  el.listeners.click({ target: { closest: () => more } });
  assert.equal(list.hasAttribute('hidden'), true);
});

test('the slot is given to the frame under its own name', () => {
  const calls = [];
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-session.js'), 'utf8'), { window: { Screens: { slot: (n, fn) => calls.push([n, typeof fn]) } } });
  assert.deepEqual(calls, [['session', 'function']]);
});

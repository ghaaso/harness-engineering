// node --test glue/js/screen-refused.test.mjs : the renderer of the screen Refused calls (ts-S12; R-097, R-103), logic only.
// It reads the groups by the count each gives, draws every statement with its mark, shows a refusal's own words only
// where they differ from the group's, draws what is not known as not known, and opens and shuts a group on a click.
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
vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-refused.js'), 'utf8'), { window });
const X = window.ScreenRefused;

const st = (says, how = 'recorded', extra = {}) => ({ says, how, quote: false, record: how === 'not known' ? 'not known: not sent' : 'recorded in a.jsonl, line 9', ...extra });
const nk = (w) => st(w + ': not known', 'not known');
const WORDS = 'tier hook: start the description with the kind of job and a colon';
const RUNS = 'runs before each Agent or Task call; set in the project settings';
// what picture::screens::refused says on two groups, as the glue lists it (each group's head with the line on when its
// hook runs after its words, ts-W4)
const FULL = { statements: [
  st('3 refused calls', 'worked out'), st('None is still stuck: each one passed on a later try', 'worked out'),
  st('tier'), st('2 times', 'worked out'), st('2 sessions', 'worked out'), st('Mon 18:51 to 19:01'), st('all passed on a later try', 'worked out'), st(WORDS), st(RUNS),
  st('Mon 18:51'), st('Get and store what the kit lost'), st(WORDS), st('started all 2 again; passed within 30 s', 'worked out'),
  st('Mon 19:01'), st('Trial of the session tool'), st('tier hook: another sentence'), st('started it again; passed within 7 s', 'worked out'),
  st('owner-report'), st('1 time', 'worked out'), st('1 session', 'worked out'), st('Mon 18:48'), st('no later allowed call is in the record', 'not known'), nk('The hook\'s words'), nk('When it runs'),
  st('Mon 18:48'), st('Trial of the session tool'), nk('Its words'), nk('What it did next')
] };

test('each group is read by the count its "times" gives', () => {
  const p = X.parts(FULL);
  assert.ok(p);
  assert.equal(p.groups.length, 2);
  assert.equal(p.groups[0].rows.length, 2);
  assert.equal(p.groups[1].rows.length, 1);
  assert.equal(p.groups[1].rows[0].next.says, 'What it did next: not known');
  assert.equal(X.count(st('1 time')), 1);
  assert.equal(X.count(st('2 times', 'not known')), 0, 'a count that is not known counts nothing');
  assert.equal(X.parts({ statements: FULL.statements.slice(0, -1) }), null, 'a list that does not add up is the frame’s plain renderer');
});

test('the hook, its words, the sessions and what each did next are drawn, each with its mark', () => {
  const h = X.html(FULL);
  assert.match(h, /<h1>Refused calls<\/h1>/);
  assert.match(h, /<b><span class="st mk-rec"[^>]*>tier<\/span><\/b>/);
  assert.match(h, /<pre><span class="st mk-rec"[^>]*>tier hook: start the description/);
  assert.match(h, /<th>When<\/th><th>Session<\/th><th>What the session did next<\/th>/);
  assert.match(h, /<td><span class="st mk-wo"[^>]*>started all 2 again; passed within 30 s/);
  assert.match(h, /aria-hidden="true">\u2713<\/span> <span class="st mk-wo"[^>]*>all passed on a later try/);
  assert.match(h, /None is still stuck/);
});

test('a refusal\'s own words appear only where they differ from the group\'s', () => {
  const h = X.html(FULL);
  assert.equal([...h.matchAll(/class="own"/g)].length, 1 + 0 + 0, 'the second tier row differs; the owner-report group has no words to differ from');
  assert.match(h, /class="own"><span class="st mk-rec"[^>]*>tier hook: another sentence/);
});

test('what is not known is drawn as not known, and no later call is never drawn as a pass', () => {
  const h = X.html(FULL);
  assert.match(h, /<span class="st mk-nk"[^>]*><i class="q"[^>]*>\?<\/i> What it did next: not known/);
  assert.match(h, /<span class="st mk-nk"[^>]*><i class="q"[^>]*>\?<\/i> no later allowed call is in the record/);
  assert.equal([...h.matchAll(/\u2713/g)].length, 1, 'only the group that all passed has the tick');
});

test('with the refusals not read the screen says not known and draws no group', () => {
  const gone = { statements: [nk('Refused calls'), nk('Whether any is still stuck')] };
  const h = X.html(gone);
  assert.ok(h);
  assert.doesNotMatch(h, /class="grp"|<table/);
  assert.equal([...h.matchAll(/class="st mk-nk"/g)].length, 2);
  assert.equal(X.html(null), null);
  assert.equal(X.html({ statements: [] }), null);
  const el = { innerHTML: '' };
  X.render(el, { statements: [], error: 'the data could not be read' }, { args: {} });
  assert.match(el.innerHTML, /What this screen says: not known/);
});

test('with no refusal found the screen says so and has no group', () => {
  const h = X.html({ statements: [st('No refused call found'), st('Nothing is stuck')] });
  assert.match(h, /No refused call found/);
  assert.doesNotMatch(h, /class="grp"/);
});

test('every text is escaped', () => {
  const l = FULL.statements.map((s) => ({ ...s }));
  l[7].says = '<img src=x onerror=alert(1)> & "q"'; l[9].says = '"><script>x</script>';
  const h = X.html({ statements: l });
  assert.doesNotMatch(h, /<img|<script/);
  assert.match(h, /&lt;img src=x onerror=alert\(1\)&gt; &amp; &quot;q&quot;/);
});

test('a click on the head of a group opens or shuts it, and the first group starts open', () => {
  const node = (o = {}) => ({ attrs: {}, getAttribute(a) { return this.attrs[a]; }, setAttribute(a, v) { this.attrs[a] = v; }, removeAttribute(a) { delete this.attrs[a]; }, ...o });
  const body = node({ attrs: { hidden: '' } }), head = node({ attrs: { 'aria-expanded': 'false' }, nextElementSibling: body });
  const el = { innerHTML: '', listeners: [], addEventListener(t, f) { this.listeners.push(f); } };
  X.render(el, FULL, { args: {} });
  X.render(el, FULL, { args: {} });
  assert.equal(el.listeners.length, 1, 'drawn twice, listened to once');
  assert.match(el.innerHTML, /data-group="0"><button[^>]*aria-expanded="true"/);
  assert.match(el.innerHTML, /data-group="1"><button[^>]*aria-expanded="false"/);
  el.listeners[0]({ target: { closest: () => head } });
  assert.equal(head.attrs['aria-expanded'], 'true');
  assert.equal('hidden' in body.attrs, false);
  el.listeners[0]({ target: { closest: () => head } });
  assert.equal('hidden' in body.attrs, true);
});

test('the slot is given to the frame under its own name', () => {
  const calls = [];
  vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-refused.js'), 'utf8'), { window: { Screens: { slot: (n, fn) => calls.push([n, typeof fn]) } } });
  assert.deepEqual(calls, [['refused', 'function']]);
});

test('under the title of each group: when its hook runs and where it is set up, or that this is not known (ts-W4)', () => {
  const p = X.parts(FULL);
  assert.ok(p);
  assert.equal(p.groups.length, 2);
  assert.equal(p.groups[0].runs.says, RUNS);
  assert.equal(p.groups[1].runs.says, 'When it runs: not known');
  const h = X.html(FULL);
  assert.match(h, /<b><span class="st mk-rec"[^>]*>tier<\/span><\/b><small class="runs"><span class="st mk-rec"[^>]*>runs before each Agent or Task call; set in the project settings<\/span><\/small>/);
  assert.match(h, /<small class="runs"><span class="st mk-nk"[^>]*><i class="q"[^>]*>\?<\/i> When it runs: not known<\/span><\/small>/);
  assert.equal([...h.matchAll(/class="runs"/g)].length, 2, 'one line a group');
});

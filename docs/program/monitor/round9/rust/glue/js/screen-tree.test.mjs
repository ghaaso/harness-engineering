// node --test glue/js/screen-tree.test.mjs : the renderer of the screen One coordinator (picture 02; ts-S9; R-090, R-095,
// R-096, R-098), logic only. It reads the Rust screen's statements by the counts their heads give, lays the tree out with
// the coordinator on top and each "continued by" line inside its column (no line crosses a box), draws each statement with
// its mark and what is not known as not known, opens a session from its box and says why "Open in the app" cannot act.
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
vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-tree.js'), 'utf8'), { window });
const X = window.ScreenTree;

const st = (says, how = 'recorded', extra = {}) => ({ says, how, quote: false, record: how === 'not known' ? 'not known: not sent' : 'recorded in root.jsonl, line 60', ...extra });
const nk = (w) => st(w + ': not known', 'not known');
const q = (w) => st('“' + w + '”', 'recorded', { quote: true });
// one row as picture::screens::tree gives it: title, word (about its session), reported, plan, reason, continued by, tokens
const row = (id, title, word, at, plan, cont, tokens) => [
  st(title), st(word, 'worked out', { about: { session: id, fact: 'status', value: word } }), st(at), st(plan), q('Brief: ' + title + '.'),
  cont ? st('Continued by ' + cont, 'worked out') : st('Not continued', 'worked out'), st(tokens, 'worked out')];
const C1 = 'Get and store the lost genetics and chemistry', D1 = 'Read the lost genetics and chemistry texts';
const C2 = 'Get and store what the session tree lost', D2 = 'Read the session tree’s lost texts, group 1';
const C3 = 'Get and store what the kit’s other fields lost', D3 = 'Read the kit’s other fields’ lost texts';
const ROWS = [
  row('root', 'Harness architecture v2 design gaps', 'stopped, no report', 'last report Mon 19:31', '0 of 3 steps marked done', null, '98.1 of 110.0 M tokens'),
  row('c1', C1, 'reported', 'Mon 19:21', '0 of 3 steps marked done', D1, '24.0 of 32.0 M tokens'),
  row('d1', D1, 'new report', 'Mon 23:22', '3 of 7 steps marked done', null, '4.5 of 12.5 M tokens'),
  row('c2', C2, 'reported', 'Mon 19:12', '0 of 7 steps marked done', D2, '17.9 of 30.0 M tokens'),
  row('d2', D2, 'new report', 'Mon 23:18', '2 of 5 steps marked done', null, '6.8 of 12.5 M tokens'),
  row('c3', C3, 'reported', 'Mon 19:07', '0 of 5 steps marked done', D3, '15.7 of 22.0 M tokens'),
  row('d3', D3, 'new report', 'Mon 23:15', '2 of 6 steps marked done', null, '4.5 of 12.0 M tokens')
];
const PANEL = [
  st('Its last turn ended and no report follows it. A plan step was in progress and nothing it started is working.', 'worked out'),
  st('Why it stopped is not recorded.', 'not known'),
  st('3 steps, 0 marked done', 'worked out'),
  st('Check what the reading sessions left and count tokens · in progress'), st('Record the wave in the round’s state file · not begun'), st('Report the counts and what is left · not begun'),
  st('Mon 19:31'), q('Three reading sessions are started and each is waiting.'), st('Mon 19:28'), q('start when limit resets'),
  st('98.1 of 110 M, 89 % of the cap', 'worked out'), q('under your 110 M cap')
];
const FULL = { statements: [st('Harness architecture v2 design gaps'), st('6 sessions it started', 'worked out'), ...ROWS.flat(), ...PANEL] };

test('the rows are read by the count of sessions it started and the plan by its head', () => {
  const p = X.parts(FULL);
  assert.ok(p);
  assert.equal(p.rows.length, 7);
  assert.equal(p.rows[2].title.says, D1);
  assert.equal(p.steps.length, 3);
  assert.equal(p.cap.says, '“under your 110 M cap”');
  assert.equal(X.sessionOf(p.rows[3]), 'c2');
  assert.equal(X.parts({ statements: FULL.statements.slice(0, -1) }), null, 'a list that does not add up is the frame’s plain renderer');
  assert.equal(X.parts(null), null);
  const none = X.parts({ statements: [nk('Coordinator'), nk('Sessions it started'), nk('How its word is known'), nk('Why it stopped'), nk('Plan'), nk('When it last reported'), nk('Last report'), nk('When you last wrote to it'), nk('Your last word'), nk('Tokens of its tree'), nk('Its cap')] });
  assert.ok(none, 'a screen with nothing known still adds up');
  assert.equal(none.rows.length, 0);
});

test('each continuation stands under the session it continued and no line crosses a box', () => {
  const p = X.parts(FULL), lay = X.layout(p.rows);
  assert.equal(lay.boxes.length, 7);
  const at = Object.fromEntries(lay.boxes.map((b) => [X.sessionOf(p.rows[b.i]), b]));
  for (const [c, d] of [['c1', 'd1'], ['c2', 'd2'], ['c3', 'd3']]) {
    assert.equal(at[d].x, at[c].x, d + ' is in ' + c + '’s column');
    assert.ok(at[d].y > at[c].y + at[c].h, d + ' is under ' + c);
  }
  assert.ok(at.c1.x < at.c2.x && at.c2.x < at.c3.x, 'the columns in the rows’ order');
  assert.ok(at.root.y + at.root.h < at.c1.y, 'the coordinator on top');
  assert.equal(lay.lines.filter((l) => l.kind === 'continued').length, 3);
  assert.equal(lay.labels.length, 3);
  assert.equal(X.crossings(lay).length, 0, 'continued-by and started lines cross 0 boxes');
});

test('no line crosses a box with many columns, long titles and long chains', () => {
  const rows = [ROWS[0]];
  for (let c = 0; c < 6; c++) {
    const t = 'Column ' + c + ' ' + 'with a long title that wraps over several lines of the box '.repeat(c % 3 + 1);
    rows.push(row('h' + c, t, 'reported', 'Mon 19:00', '1 of 2 steps marked done', c % 2 ? null : 'Next ' + c, '1.0 M tokens'));
    if (c % 2 === 0) { rows.push(row('n' + c, 'Next ' + c, 'new report', 'Mon 20:00', '0 of 1 steps marked done', 'Third ' + c, '1.0 M tokens')); rows.push(row('t' + c, 'Third ' + c, 'working', 'No report', 'No plan record yet', null, '1.0 M tokens')); }
  }
  const p = X.parts({ statements: [st('Big'), st((rows.length - 1) + ' sessions it started', 'worked out'), ...rows.flat(), ...PANEL] });
  assert.ok(p);
  const lay = X.layout(p.rows);
  assert.equal(lay.boxes.length, rows.length);
  assert.equal(lay.lines.filter((l) => l.kind === 'continued').length, 6);
  assert.equal(X.crossings(lay).length, 0);
  // the check itself sees a line that runs through a box
  const bad = { boxes: lay.boxes, lines: [{ kind: 'continued', d: [[lay.boxes[1].x + 10, 0], [lay.boxes[1].x + 10, lay.h]] }] };
  assert.ok(X.crossings(bad).length > 0);
});

test('a "continued by" that names a session outside the tree joins nothing', () => {
  const rows = [ROWS[0], row('c1', C1, 'reported', 'Mon 19:21', '0 of 3 steps marked done', 'Another coordinator’s reader, a session outside this tree', '1.0 M tokens'), row('c2', C2, 'reported', 'Mon 19:12', '0 of 7 steps marked done', null, '1.0 M tokens')];
  const p = X.parts({ statements: [st('T'), st('2 sessions it started', 'worked out'), ...rows.flat(), ...PANEL] });
  const lay = X.layout(p.rows);
  assert.equal(lay.lines.filter((l) => l.kind === 'continued').length, 0);
  assert.notEqual(lay.boxes[1].x, lay.boxes[2].x, 'two columns');
  assert.equal(X.continues(p.rows[1], p.rows[2]), false);
});

test('the boxes and the panel are drawn, each statement with its mark', () => {
  const h = X.html(FULL);
  assert.equal((h.match(/class="tb[ "]/g) || []).length, 7, 'one box per session');
  assert.match(h, /class="tb root stop" data-tsession="root"/);
  assert.match(h, /data-tsession="d2"/);
  assert.equal((h.match(/class="lab"/g) || []).length, 3, 'three "continued by" lines');
  assert.equal((h.match(/<path class="dash"/g) || []).length, 3);
  assert.match(h, /mk-wo[^>]*>stopped, no report/);
  assert.match(h, /aria-label="0 of 3 steps"/);
  assert.match(h, /aria-label="75 % of its cap"/, 'the box’s tokens against its cap');
  assert.match(h, /class="bar hot"[^>]*aria-label="89 % of its cap"/, 'the tree’s tokens past 80 % of the cap');
  assert.match(h, /mk-nk[^>]*><i class="q" aria-hidden="true">\?<\/i> Why it stopped is not recorded\./);
  assert.match(h, /mk-q[^>]*>“under your 110 M cap”/, 'the cap in the session’s own words');
  assert.match(h, /mk-q[^>]*>“start when limit resets”/);
  assert.match(h, /Record the wave in the round’s state file/);
  assert.match(h, /Open in the app/);
});

test('with no cap in its records the panel says so as not known and draws no bar', () => {
  const s = FULL.statements.slice();
  s[s.length - 2] = st('98.1 M', 'worked out');
  s[s.length - 1] = st('No cap in its records', 'not known');
  const h = X.html({ statements: s });
  assert.match(h, /mk-nk[^>]*><i class="q" aria-hidden="true">\?<\/i> No cap in its records/);
  assert.doesNotMatch(h.split('<aside>')[1], /% of its cap/, 'no bar in the panel');
});

test('a box opens its session, the crumb goes to Now, and Open in the app says why it cannot act', () => {
  const sent = [], why = { innerHTML: '' };
  const el = { querySelector: (s) => (s === '[data-twhy]' ? why : null) };
  const h = X.onClick(el, (d) => sent.push(d));
  const target = (attrs) => ({ closest: () => ({ hasAttribute: (k) => k in attrs, getAttribute: (k) => attrs[k] }) });
  h({ target: target({ 'data-tsession': 'c2' }) });
  h({ target: target({ 'data-tnow': '' }) });
  h({ target: target({ 'data-tapp': '' }) });
  h({ target: { closest: () => null } });
  assert.deepEqual(JSON.parse(JSON.stringify(sent)), [{ screen: 'session', args: { session: 'c2' } }, { screen: 'now', args: {} }]);
  assert.match(why.innerHTML, /not connected/);
  assert.ok(Screens.BUILT.includes('session'), 'the screen a box opens is built');
});

test('the slot is given to the frame and a screen that was not read is drawn plainly', () => {
  assert.equal(typeof Screens.renderer('tree'), 'function');
  const el = { innerHTML: '', addEventListener: () => {} };
  Screens.renderer('tree')(el, { statements: [], error: 'The screen could not be read: x' }, {});
  assert.match(el.innerHTML, /One coordinator and its sessions/);
  assert.match(el.innerHTML, /could not be read/);
  Screens.renderer('tree')(el, FULL, {});
  assert.match(el.innerHTML, /class="tx"/);
});

// ts-W4: picture 02's last-record time and side-chat line. The Rust screen adds them after the panel: the panel's last
// record and side note, then each row's last record and side chats, so every earlier place stays.
const SIDE_NOTE = 'The side chat’s 9.5 M is left out: part of it is copied from the session it was split from.';
const LAST = ['Mon 23:24', 'Mon 19:22', 'Mon 23:23', 'Mon 19:13', 'Mon 23:19', 'Mon 19:08', 'Mon 23:16'];
const TAIL = [st('Mon 23:24, 3 h 34 min ago', 'worked out'), st(SIDE_NOTE, 'not known'),
  ...LAST.flatMap((t, k) => [st(t), k === 3 ? st('1 side chat, archived', 'worked out') : st('No side chat', 'worked out')])];
const WITH = { statements: [...FULL.statements, ...TAIL] };

test('the coordinator box and panel give its last record time, and a session with a side chat says so (ts-W4)', () => {
  const p = X.parts(WITH);
  assert.ok(p, 'the added statements are read');
  assert.equal(p.rows[0].last.says, 'Mon 23:24');
  assert.equal(p.rows[3].side.says, '1 side chat, archived');
  assert.equal(p.lastAt.says, 'Mon 23:24, 3 h 34 min ago');
  const h = X.html(WITH);
  assert.match(h, /stopped, no report<\/span> &middot; <span class="st mk-rec"[^>]*>Mon 23:24<\/span><\/span>/, 'the box of a session that stopped shows its last record');
  assert.match(h, /reported<\/span> &middot; <span class="st mk-rec"[^>]*>Mon 19:12<\/span>/, 'a reported box keeps its report time');
  assert.match(h, /<p>[^]*stopped, no report<\/span> &middot; <span class="st mk-wo"[^>]*>Mon 23:24, 3 h 34 min ago<\/span><\/p>/);
  assert.equal([...h.matchAll(/class="sm side"><span class="st mk-wo"[^>]*>1 side chat, archived/g)].length, 1, 'one box has a side chat');
  assert.doesNotMatch(h, /No side chat/, 'no line where there is none');
  assert.match(h, /<p class="sm side"><span class="st mk-nk"[^>]*><i class="q"[^>]*>\?<\/i> The side chat’s 9.5 M is left out/);
  const lay = X.layout(p.rows), b = (i) => lay.boxes.find((x) => x.i === i);
  assert.ok(b(3).h > b(5).h, 'the box with the side-chat line is taller by it');
  assert.equal(X.crossings(lay).length, 0);
});

test('with the last record and the side chats not known, the box keeps its report time and says not known (ts-W4)', () => {
  const tail = [nk('Its last record'), nk('Its side chats'), ...LAST.flatMap(() => [nk('Its last record'), nk('Its side chats')])];
  const h = X.html({ statements: [...FULL.statements, ...tail] });
  assert.ok(h);
  assert.match(h, /stopped, no report<\/span> &middot; <span class="st mk-rec"[^>]*>last report Mon 19:31<\/span>/);
  assert.equal([...h.matchAll(/class="sm side"><span class="st mk-nk"[^>]*><i class="q"[^>]*>\?<\/i> Its side chats: not known/g)].length, 8, 'each of the seven boxes and the panel');
  assert.equal(X.parts({ statements: [...FULL.statements, ...TAIL.slice(0, -1)] }), null, 'a tail that does not add up is drawn plainly');
});

// the cause of the sideways scroll: the columns were laid out at a fixed 330 px box and 105 px gap whatever the room, so six
// children made a tree 2,500 px wide in a 1,262 px place beside the panel
const manyRows = (n) => {
  const rows = [ROWS[0]];
  for (let c = 0; c < n; c++) rows.push(row('k' + c, 'Child ' + c + ' reads the texts of group ' + c, 'reported', 'Mon 19:00', '1 of 2 steps marked done', null, '1.0 of 2.0 M tokens'));
  return rows;
};
const fixtureOf = (rows) => ({ statements: [st('Big'), st((rows.length - 1) + ' sessions it started', 'worked out'), ...rows.flat(), ...PANEL] });
const reach = (lay) => Math.max(...lay.boxes.map((b) => b.x + b.w));

test('at 1870 px every child of a coordinator with six lies inside the room beside the panel, as at three', () => {
  const room = 1870 - 48 - 450 - 40;
  for (const n of [3, 6]) {
    const lay = X.layout(X.parts(fixtureOf(manyRows(n))).rows, room);
    assert.equal(lay.boxes.length, n + 1);
    assert.ok(lay.w <= room, n + ' children: the tree is ' + lay.w + ' px in ' + room);
    assert.ok(reach(lay) <= room && Math.min(...lay.boxes.map((b) => b.x)) >= 0);
    assert.equal(X.crossings(lay).length, 0);
  }
  assert.equal(X.layout(X.parts(fixtureOf(manyRows(3))).rows, room).boxes[1].w, 330, 'three children keep the picture’s box');
});

test('at 1000 px the page stacks and the tree has the whole width (four columns; more than that narrower than 150 px a box scrolls)', () => {
  const lay = X.layout(X.parts(fixtureOf(manyRows(4))).rows, 1000 - 48);
  assert.ok(lay.w <= 952);
  assert.equal(X.crossings(lay).length, 0);
});

test('the drawn tree is no wider than the window gives it, at 1870 and at 1000 px', () => {
  for (const [width, room] of [[1870, 1262], [1000, 952]]) {
    const ctx = { window: { Screens, innerWidth: width } };
    vm.runInNewContext(fs.readFileSync(path.join(HERE, 'screen-tree.js'), 'utf8'), ctx);
    const h = ctx.window.ScreenTree.html(fixtureOf(manyRows(width > 1000 ? 6 : 4)));
    const w = Number(/class="tc"[^>]*style="width:(\d+)px/.exec(h)[1]);
    assert.ok(w <= room, width + ' px window: tree ' + w + ' px, room ' + room);
  }
});

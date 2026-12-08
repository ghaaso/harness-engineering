// ts-S1 (owner: r58-1012): the screens oracle. facts.json of the approved pictures becomes the statements each screen must make;
// a build without a screen export fails every screen check; a planted build that makes the statements passes, and one with a
// statement removed or marked otherwise fails by that statement's id (FM-01.breakit for these checks).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { CannotRun } from './lib.mjs';
import { STATUS_WORDS } from './first-page-oracle.mjs';
import { SCREENS, NOW_SCREENS, ORACLE_DIR, expected, compare, bindOf, wordCounts, screenCheck, wordsCheck, readOracle, QUESTION_MS, READING_MS } from './screens-oracle.mjs';

// the picture's facts.json as frozen in the oracle folder (its sha256 is the line checks/oracle.sha256 holds; readOracle checks it)
readOracle();
const facts = JSON.parse(fs.readFileSync(path.join(ORACLE_DIR, 'facts.json'), 'utf8'));
const E = expected(facts);
const find = (n, says) => E.screens[n].statements.find((s) => s.says === says);
const asBuilt = (n) => E.screens[n].statements.map((s) => ({ says: s.says, how: s.how }));

test('facts.json becomes the statements of each of the fourteen screens', () => {
  assert.deepEqual(Object.keys(E.screens).sort(), SCREENS.map((s) => s.n));
  const n = Object.values(E.screens).reduce((a, s) => a + s.statements.length, 0);
  assert.equal(n + E.shared.length, facts.facts.length);
  assert.equal(E.shared.length, 2);
  for (const s of SCREENS) { assert.equal(E.screens[s.n].check, s.check); assert.ok(E.screens[s.n].statements.length > 0, s.n); }
  const ids = Object.values(E.screens).flatMap((s) => s.statements.map((x) => x.id));
  assert.equal(new Set(ids).size, ids.length);
  for (const x of Object.values(E.screens).flatMap((s) => s.statements)) assert.ok(['recorded', 'worked out', 'not known', 'the session says'].includes(x.how), x.how);
  assert.equal(E.screens['03'].now, QUESTION_MS); assert.equal(E.screens['01'].now, READING_MS);
});

test('a number from the picture\'s own reading is not a floor; a recorded stretch is', () => {
  assert.equal(find('01', '2 of 28 you started').bind, 'pattern');
  assert.equal(find('07', '141.4 M tokens in the last 24 hours in this project').bind, 'pattern');
  assert.equal(find('06', '25 in the last 24 hours').bind, 'at-least');
  assert.equal(find('05', '4 helper starts refused at Mon 18:55').bind, 'at-least');
  assert.equal(find('01', '5 other projects not read').bind, 'scope');
  assert.equal(find('04', 'Mon 19:28 to 02:52').bind, 'exact');
  assert.equal(find('07', 'No cap for this session is in its records.').bind, 'exact');
  assert.equal(bindOf({ says: '3 of 6 steps', record: 'its plan record: steps the session marked done' }), 'exact');
  for (const x of Object.values(E.screens).flatMap((s) => s.statements)) if (x.bind !== 'exact') assert.ok(x.why, x.id);
});

test('the expected statements pass; one removed or marked otherwise fails by its id', () => {
  for (const s of SCREENS) assert.deepEqual(compare(E.screens[s.n].statements, asBuilt(s.n)), [], s.n);
  const want = E.screens['04'].statements, gone = find('04', 'Mon 19:28 to 02:52');
  const miss = compare(want, asBuilt('04').filter((g) => g.says !== gone.says));
  assert.deepEqual(miss.map((m) => [m.id, m.why]), [[gone.id, 'not said']]);
  const marked = asBuilt('04').map((g) => g.says === gone.says ? { ...g, how: 'worked out' } : g);
  assert.deepEqual(compare(want, marked).map((m) => m.id), [gone.id]);
  assert.match(compare(want, marked)[0].why, /marked worked out \(wanted recorded\)/);
});

test('at-least, pattern, scope and a session\'s own words', () => {
  const r = find('06', '25 in the last 24 hours');
  assert.deepEqual(compare([r], [{ says: '27 in the last 24 hours', how: 'recorded' }]), []);
  assert.equal(compare([r], [{ says: '20 in the last 24 hours', how: 'recorded' }]).length, 1);
  assert.deepEqual(compare([find('01', '2 of 28 you started')], [{ says: '3 of 31 you started', how: 'recorded' }]), []);
  assert.equal(compare([find('01', '2 of 28 you started')], [{ says: '3 of 31 others started', how: 'recorded' }]).length, 1);
  assert.deepEqual(compare([find('01', '5 other projects not read')], [{ says: 'Read: every project on this PC', how: 'recorded' }]), []);
  const q = E.screens['02'].statements.find((s) => s.how === 'the session says');
  assert.deepEqual(compare([q], [{ says: q.says, how: 'recorded', quote: true }]), []);
  assert.equal(compare([q], [{ says: q.says, how: 'recorded' }]).length, 1);
});

test('R-092 as changed: the seven words, and the Now screens\' words are among them', () => {
  assert.deepEqual(STATUS_WORDS, ['working', 'asks you', 'stopped, no report', 'reported', 'new report', 'finished', 'not known']);
  for (const n of NOW_SCREENS) {
    const c = wordCounts(E.screens[n].statements);
    assert.ok(Object.keys(c).every((w) => STATUS_WORDS.includes(w)), n);
    assert.ok(c.working > 0 && c['stopped, no report'] === 1, n + ' ' + JSON.stringify(c));
  }
});

// a Wasm pair in a temp folder: picture.js with or without screen(); the reader's data a file
function planted(withScreen, make) {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'screens-planted-')), js = path.join(d, 'picture.js');
  fs.writeFileSync(js, 'export function initSync() {}\nexport function update() {}\n' + (withScreen ? 'export function screen(n, a) { return globalThis.__plantedScreen(n, a); }\n' : ''));
  fs.writeFileSync(path.join(d, 'picture_bg.wasm'), ''); fs.writeFileSync(path.join(d, 'data.json'), '{}');
  globalThis.__plantedScreen = make;
  return { wasmJs: js, expected: E, opts: { 'screens-data': path.join(d, 'data.json'), 'screens-data-03': path.join(d, 'data.json') } };
}

test('fail-first: a build with no screen export fails every screen check and the word check', async () => {
  const ctx = planted(false);
  for (const s of SCREENS) await assert.rejects(() => screenCheck(s.n, ctx), (e) => e instanceof CannotRun && /no screen export/.test(e.message), s.check);
  await assert.rejects(() => wordsCheck(ctx), (e) => e instanceof CannotRun && /no screen export/.test(e.message));
});

test('a planted build that makes the statements passes; one statement fewer fails', async () => {
  const ok = planted(true, (n) => JSON.stringify({ statements: asBuilt(n) }));
  for (const s of SCREENS) assert.equal((await screenCheck(s.n, ok)).pass, true, s.check);
  assert.equal((await wordsCheck(ok)).pass, true);
  const less = planted(true, (n) => JSON.stringify({ statements: asBuilt(n).slice(1) }));
  const r = await screenCheck('09', less);
  assert.equal(r.pass, false); assert.match(r.value, /^1 of \d+ statements missing.*S09\.01/);
  const extraWorking = planted(true, (n) => JSON.stringify({ statements: [...asBuilt(n), { says: 'working', how: 'worked out' }] }));
  assert.equal((await wordsCheck(extraWorking)).pass, false);
});

test('the frozen oracle is expected(facts.json) of the approved pictures', () => {
  const F = readOracle();
  assert.deepEqual(F.screens, E.screens); assert.deepEqual(F.shared, E.shared);
});

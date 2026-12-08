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

// ---- ts-S22: the bodies of C-101.b and C-116 (CHECKS.md 3.J as ts-S1 wrote them; owner: r58-1012)
import { spawnSync } from 'node:child_process';
import { HERE } from './lib.mjs';
import { FOLD_PX, judgeNeedsInView, partOf, stripLimits, REMOVALS, judgeRemoval, c116 } from './screens-oracle.mjs';

test('fail-first: run.mjs lists C-101.b and C-116 with a body, not "check body not written"', () => {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'c116-run-')), t = path.join(d, 'targets.json'), fx = path.join(d, 'fx');
  // a build entry that passes run.mjs's "is it built" (an exe that exists) and stops each body before it starts anything:
  // no page address (C-101.b) and no Wasm pair (C-116)
  fs.mkdirSync(fx); fs.writeFileSync(t, JSON.stringify({ build: { exe: process.execPath, wasmJs: path.join(d, 'no-pair', 'picture.js') } }));
  const r = spawnSync(process.execPath, [path.join(HERE, 'run.mjs'), '--only', 'C-101.b,C-116', '--targets', t, '--fixture', fx], { encoding: 'utf8', timeout: 120e3, windowsHide: true });
  const out = r.stdout + r.stderr;
  assert.match(out, /^FAIL C-101\.b floor /m); assert.match(out, /^FAIL C-116 floor /m);   // still listed; nothing built here
  assert.doesNotMatch(out, /check body not written/, out);
});

test('C-101.b: the block within the first 1,050 px passes; below it, hidden or missing fails', () => {
  assert.equal(FOLD_PX, 1050);
  assert.equal(judgeNeedsInView({ kind: 'headline', text: 'Harness v2 is asking you a question', top: 96, bottom: 214, shown: true }).pass, true);
  assert.equal(judgeNeedsInView({ kind: 'none asking', text: 'No session is asking you a question', top: 900, bottom: 1050, shown: true }).pass, true);
  assert.equal(judgeNeedsInView({ kind: 'headline', text: 'x', top: 1010, bottom: 1092, shown: true }).pass, false);
  assert.equal(judgeNeedsInView({ kind: 'headline', text: 'x', top: 96, bottom: 214, shown: false }).pass, false);
  assert.equal(judgeNeedsInView({ kind: 'headline', text: 'x', why: 'the headline has no buttons' }).pass, false);
  assert.match(judgeNeedsInView(null).value, /no block of what needs him/);
});

test('C-116: the parts of the fixture, and a brief\'s cap line taken out of every string', () => {
  assert.equal(partOf('repo/.claude/logs/tier-routes.jsonl'), 'hook logs');
  assert.equal(partOf('home/AppData/Local/Claude-Data/p/claude-code-sessions/a/local_1.json'), 'app records');
  assert.equal(partOf('home/AppData/Local/dev.harness.session-tool/cache.bin'), 'cache');
  assert.equal(partOf('repo/library/INDEX.md'), 'state files'); assert.equal(partOf('repo/.claude/settings.json'), 'state files');
  assert.equal(partOf('home/.claude/projects/p/s.jsonl'), 'sessions');
  const line = JSON.stringify({ type: 'user', message: { content: [{ type: 'text', text: 'Build it.\ntoken limit 4 M (expected about 2.5 M, basis r57-0173)\nGo.' }] } });
  const out = stripLimits(line + '\nnot json token limit 3 M\n');
  assert.equal(JSON.parse(out.split('\n')[0]).message.content[0].text, 'Build it.\n\nGo.');
  assert.equal(out.split('\n')[1], 'not json token limit 3 M');
  assert.equal(stripLimits('{"a":"no \\"token limit\\" line"}'), '{"a":"no \\"token limit\\" line"}');
});

test('C-116: what rests on each removed source, as the oracle records how each statement is known', () => {
  const byName = Object.fromEntries(REMOVALS.map((r) => [r.name, r]));
  const all = (n) => ({ [n]: asBuilt(n) });
  // everything said: each removal names the statements said with a value although their source is gone
  const said = (name) => REMOVALS.length && judgeRemoval(E, byName[name], Object.fromEntries(SCREENS.map((s) => [s.n, asBuilt(s.n)]))).said;
  assert.deepEqual(said('the hook logs'), [find('05', 'the check found file paths and unit names in it').id]);
  assert.deepEqual(said("the app's records"), [find('02', '1 side chat, archived').id]);
  assert.deepEqual(said('the state files'), []);
  assert.deepEqual(said("the briefs' token limits").sort(), [find('05', 'Cap from its brief.').id, find('07', 'the fullest is at 53 % of its cap').id].sort());
  // without the hook logs the transcript's count may be smaller (R-097): bound by its words; the words still required
  const logs = byName['the hook logs'], six = asBuilt('06').map((g) => (g.says === '25 in the last 24 hours' ? { ...g, says: '19 in the last 24 hours' } : g));
  assert.deepEqual(judgeRemoval(E, logs, { '06': six }), { missing: [], said: [] });
  assert.deepEqual(judgeRemoval(E, logs, { '06': six.filter((g) => g.says !== 'all passed on a later try') }).missing.length > 0, true);
  // a statement resting on the removed source marked not known passes; the others as C-101 to C-114
  const app = byName["the app's records"], two = asBuilt('02').map((g) => (g.says === '1 side chat, archived' ? { ...g, how: 'not known' } : g));
  assert.deepEqual(judgeRemoval(E, app, { '02': two }), { missing: [], said: [] });
  assert.deepEqual(judgeRemoval(E, app, all('13')), { missing: [], said: [] });   // "the app's record or its last report": not the app alone
});

// a small fixture with every part, a planted reader that says which parts it found, and a planted Wasm pair
function smallFixture() {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'c116-fx-')), w = (r, s) => { fs.mkdirSync(path.dirname(path.join(d, r)), { recursive: true }); fs.writeFileSync(path.join(d, r), s); };
  w('fixture.json', JSON.stringify({ now: READING_MS }));
  w('home/.claude/projects/p/a.jsonl', JSON.stringify({ type: 'user', message: { content: 'Do it.\ntoken limit 32 M (expected about 20 M, basis r57-0173)' } }) + '\n');
  w('home/.claude/projects/p/b.jsonl', '{"type":"assistant"}\n');
  w('home/AppData/Local/Claude-Data/prof/claude-code-sessions/x/local_1.json', '{}');
  w('home/AppData/Local/dev.harness.session-tool/cache.json', '{"app":true,"logs":true}');
  w('repo/.claude/logs/tier-routes.jsonl', '{"decision":"deny"}\n'); w('repo/.claude/settings.json', '{}'); w('repo/library/INDEX.md', '# board\n');
  const reader = path.join(d, 'reader.mjs');
  fs.writeFileSync(reader, "import fs from 'node:fs'; import path from 'node:path';\nconst a = process.argv, v = (k) => a[a.indexOf(k) + 1], h = v('--home'), r = v('--repo');\n" +
    "if (fs.existsSync(path.join(h, 'AppData/Local/dev.harness.session-tool'))) { console.error('a cache was copied'); process.exit(3); }\n" +
    "console.log(JSON.stringify({ now: Number(v('--now')), logs: fs.existsSync(v('--logs')), app: fs.existsSync(path.join(h, 'AppData/Local/Claude-Data')), state: fs.existsSync(path.join(r, 'library/INDEX.md')), limit: /token limit \\d/.test(fs.readFileSync(path.join(h, '.claude/projects/p/a.jsonl'), 'utf8')), linked: fs.statSync(path.join(h, '.claude/projects/p/b.jsonl')).nlink }));\n");
  return { dir: d, reader: '"' + process.execPath + '" "' + reader + '" --now {now} --home "{home}" --repo "{repo}" --logs "{logs}"' };
}
function plantedPair(make) {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'c116-pair-')), js = path.join(d, 'picture.js');
  fs.writeFileSync(js, 'let data = null;\nexport function initSync() {}\nexport function update(t) { data = JSON.parse(t); }\nexport function screen(n, a) { return globalThis.__c116Screen(n, data, a); }\n');
  fs.writeFileSync(path.join(d, 'picture_bg.wasm'), '');
  globalThis.__c116Screen = make;
  return js;
}
// the statements a build makes when it draws what rests on a missing source as not known
const honest = (n, data) => asBuilt(n).map((g) => {
  const st = E.screens[n].statements.find((s) => s.says === g.says), rec = String(st.record).replace(/[’]/g, "'");
  const gone = (!data.logs && /\blog record\b/.test(rec)) || (!data.app && /\bapp's record/.test(rec) && !/\bor\b|which agree/.test(rec)) || (!data.limit && /token limit\W{0,3}\d|caps? in (?:their|its) briefs?/.test(rec));
  return gone ? { ...g, how: 'not known' } : g;
});

test('C-116 on a small fixture: an honest build passes; one that keeps a removed value, or throws, fails; the fixture is untouched', async () => {
  const fx = smallFixture(), before = fs.readFileSync(path.join(fx.dir, 'home/.claude/projects/p/a.jsonl'), 'utf8'), seen = [];
  const ctx = (js) => ({ wasmJs: js, expected: E, screensFixture: fx.dir, opts: { reader: fx.reader } });
  const ok = await c116(ctx(plantedPair((n, data, a) => { seen.push(data); assert.equal(JSON.parse(a).now, n === '03' ? QUESTION_MS : READING_MS); return JSON.stringify({ statements: honest(n, data) }); })));
  assert.equal(ok.pass, true, ok.value); assert.match(ok.value, /^0 of 4 removals fail/);
  // each removal took its part out and nothing else; the other session file is a link to the fixture's, the cache never copied
  const parts = [...new Map(seen.map((s) => [JSON.stringify([s.logs, s.app, s.state, s.limit]), s])).keys()].sort();
  assert.deepEqual(parts, [[false, true, true, true], [true, false, true, true], [true, true, false, true], [true, true, true, false]].map((x) => JSON.stringify(x)).sort());
  assert.ok(seen.every((s) => s.linked >= 2));
  assert.equal(fs.readFileSync(path.join(fx.dir, 'home/.claude/projects/p/a.jsonl'), 'utf8'), before);
  const keeps = await c116(ctx(plantedPair((n) => JSON.stringify({ statements: asBuilt(n) }))));
  assert.equal(keeps.pass, false); assert.match(keeps.value, /^3 of 4 removals fail/);
  assert.match(keeps.value, new RegExp("app's records removed: 0 errors, 1 said with a value \\(" + find('02', '1 side chat, archived').id));
  const throws = await c116(ctx(plantedPair((n, data) => { if (!data.logs && n === '06') throw new Error('RuntimeError: unreachable'); return JSON.stringify({ statements: honest(n, data) }); })));
  assert.equal(throws.pass, false); assert.match(throws.value, /hook logs removed: 1 errors \(screen 06: RuntimeError: unreachable\)/);
});

test('fail-first: C-116 on a build with no screen export cannot run, with that reason', async () => {
  const fx = smallFixture(), d = fs.mkdtempSync(path.join(os.tmpdir(), 'c116-none-')), js = path.join(d, 'picture.js');
  fs.writeFileSync(js, 'export function initSync() {}\nexport function update() {}\n'); fs.writeFileSync(path.join(d, 'picture_bg.wasm'), '');
  await assert.rejects(() => c116({ wasmJs: js, expected: E, screensFixture: fx.dir, opts: { reader: fx.reader } }), (e) => e instanceof CannotRun && /no screen export/.test(e.message));
});

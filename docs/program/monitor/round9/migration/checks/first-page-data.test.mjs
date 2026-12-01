// Tests of first-page-data.mjs (fp-B1). Plain Node: node --test first-page-data.test.mjs
// The frozen oracle is C:/rust-work/oracle/first-page-20261201T1802Z; before the coordinator freezes it, FIRST_PAGE_ORACLE may
// name a copy of the same run (its facts.json must still be the line checks/oracle.sha256 holds). FM-01.breakit: one fact
// removed, for every fact of the oracle, is found.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { ORACLE_DIR, RULES, STATUS, readFacts, pageData, keyOf, compare, starterKnown, statusKnown } from './first-page-data.mjs';
import { known } from './truth.mjs';

const AS_OF = '2026-12-01T18:02:06.357Z', AT = Date.parse(AS_OF);
const BOTH = "launch record in its own file, and the app's record of the session agrees";
const YOU = 'its first message is marked as typed by you; no launch record';
const small = () => ({ asOf: AS_OF, sessions: [
  { id: 'aaaaaaaa', today: true, starter: { kind: 'you', how: 'recorded', record: YOU }, tookOverFrom: null, status: { word: 'finished', how: 'recorded', rule: 'archived', record: 'archived in the app at 01:10' } },
  { id: 'bbbbbbbb', today: true, starter: { kind: 'session', by: 'aaaaaaaa', how: 'recorded', record: BOTH }, tookOverFrom: { from: 'aaaaaaaa', how: 'worked out', rule: 'names the session it follows', record: 'title: "after aaaaaaaa"' }, status: { word: 'waits for you', how: 'worked out', rule: 'asked you', record: 'asked you' } },
  { id: 'cccccccc', today: false, starter: { kind: 'unknown', how: 'not known', record: 'no launch record and the first message is not marked as typed by you' }, tookOverFrom: null, status: { word: 'not known', how: 'not known', rule: '', record: 'no record' } },
] });

test('each kind of fact becomes the JSON crates/truth sends', () => {
  const d = pageData(small()), [a, b, c] = d.sessions;
  assert.equal(JSON.stringify(b.status), '{"how":"worked out","value":"waits for you","rule":"asked you"}');   // truth's own test string
  assert.deepEqual(a.starter, { how: 'recorded', value: { kind: 'you' }, place: { kind: 'read', source: 'first-page oracle: ' + YOU, at_ms: AT } });
  assert.deepEqual(b.starter.value, { kind: 'session', id: 'aaaaaaaa' });
  assert.deepEqual(b.tookOverFrom, { how: 'worked out', value: 'aaaaaaaa', rule: 'names the session it follows' });
  assert.deepEqual(a.status, { how: 'recorded', value: 'finished', place: { kind: 'read', source: 'first-page oracle: archived in the app at 01:10', at_ms: AT } });
  assert.deepEqual(c.starter, { how: 'not known', why: { kind: 'no_starter_record' } });
  assert.deepEqual(c.status, { how: 'not known', why: { kind: 'no_record' } });
  assert.deepEqual([a.expectPlace, b.expectPlace, c.expectPlace], [{ starter: 'session_line', status: 'app_record' }, { starter: 'both', status: null }, { starter: null, status: null }]);
  for (const s of d.sessions) for (const k of [s.starter, s.status]) { const r = known(k); assert.ok(r.how && r.record, s.id + ' ' + JSON.stringify(k) + ' has its basis'); }
});

test('what the truth crate has no name for is refused, never mapped near', () => {
  const bad = [
    (f) => { f.sessions[1].status.rule = 'seems done'; },
    (f) => { f.sessions[1].status.word = 'ended'; },
    (f) => { f.sessions[1].starter.how = 'guessed'; },
    (f) => { f.sessions[0].starter.record = 'it looks like him'; },
    (f) => { f.sessions[1].tookOverFrom.how = 'recorded'; },
    (f) => { f.sessions[2].id = 'aaaaaaaa'; },
    (f) => { delete f.sessions[0].status; },
  ];
  for (const change of bad) { const f = small(); change(f); assert.throws(() => pageData(f), /session /, change.toString()); }
  assert.ok(RULES.every((r) => statusKnown({ word: 'quiet', how: 'worked out', rule: r }, AT).rule === r));
  assert.ok(STATUS.every((w) => statusKnown({ word: w, how: 'worked out', rule: 'said done' }, AT).value === w));
  assert.equal(starterKnown({ kind: 'session', by: 'dfb5b020-0000', how: 'worked out', rule: 'in a turn' }, AT).value.id, 'dfb5b020');
});

test('compare: one fact removed or changed is found, and only that one', () => {
  const o = pageData(small());
  assert.deepEqual(compare(o, o.sessions), { diffs: [], extra: [] });
  const copy = () => JSON.parse(JSON.stringify(o.sessions));
  let s = copy(); delete s[1].starter; assert.deepEqual(compare(o, s).diffs, [{ id: 'bbbbbbbb', field: 'starter', want: 'recorded | session aaaaaaaa', got: 'absent' }]);
  s = copy(); s[1].tookOverFrom = null; assert.deepEqual(compare(o, s).diffs.map((x) => x.field), ['tookOverFrom']);
  s = copy(); s[1].status.rule = 'said done'; assert.deepEqual(compare(o, s).diffs.map((x) => x.field), ['status']);
  s = copy(); s[2].status = { how: 'worked out', value: 'finished', rule: 'said done' }; assert.deepEqual(compare(o, s).diffs, [{ id: 'cccccccc', field: 'status', want: 'not known', got: 'worked out | finished | said done' }]);
  s = copy().slice(1); assert.deepEqual(compare(o, s).diffs, [{ id: 'aaaaaaaa', field: 'session', want: 'present', got: 'absent' }]);
  s = [...copy(), { id: 'dddddddd' }]; assert.deepEqual(compare(o, s), { diffs: [], extra: ['dddddddd'] });
});

test('compare with places: a recorded fact must rest on the kind of place the oracle names', () => {
  const o = pageData(small()), line = { kind: 'session_line', file: 'aaaaaaaa.jsonl', line: 1 }, app = { kind: 'app_record', file: 'local_1.json', field: 'isArchived' };
  const reader = JSON.parse(JSON.stringify(o.sessions));
  reader[0].starter.place = line; reader[0].status.place = app; reader[1].starter.place = { kind: 'both', first: line, second: app };
  assert.deepEqual(compare(o, reader, { places: true }).diffs, []);
  reader[1].starter.place = line;
  assert.deepEqual(compare(o, reader, { places: true }).diffs, [{ id: 'bbbbbbbb', field: 'starter place', want: 'both', got: 'session_line' }]);
  assert.equal(compare(o, o.sessions, { places: true }).diffs.length, 3, 'the oracle\'s own read is not a reader\'s place');
});

test('the frozen oracle: every session maps, the counts agree, and every one fact removed is found', () => {
  const dir = fs.existsSync(ORACLE_DIR) ? ORACLE_DIR : process.env.FIRST_PAGE_ORACLE;
  assert.ok(dir && fs.existsSync(dir), 'the first-page oracle is not frozen at ' + ORACLE_DIR + ' (and FIRST_PAGE_ORACLE names no copy)');
  const facts = readFacts(dir, { verify: true }), o = pageData(facts), c = facts.counts;
  assert.equal(o.sessions.length, facts.sessions.length);
  const n = (field, how) => o.sessions.filter((s) => s[field].how === how).length;
  assert.equal(n('starter', 'recorded'), facts.sessions.filter((s) => s.starter.how === 'recorded').length);
  assert.equal(n('starter', 'not known'), facts.sessions.filter((s) => s.starter.how === 'not known').length);
  const today = o.sessions.filter((s) => s.today);
  assert.equal(today.length, c.sessions);
  assert.equal(today.filter((s) => s.status.how === 'recorded').length, c.status.recorded);
  assert.equal(today.filter((s) => s.status.how === 'worked out').length, c.status.workedOut);
  for (const w of STATUS) assert.equal(today.filter((s) => s.status.how !== 'not known' && s.status.value === w).length, c.status.words[w], w);
  assert.equal(o.sessions.filter((s) => s.tookOverFrom).length, c.takeOver.workedOut);
  assert.deepEqual(compare(o, o.sessions), { diffs: [], extra: [] });
  let found = 0;
  for (let i = 0; i < o.sessions.length; i++) for (const field of ['starter', 'status', 'tookOverFrom']) {
    if (!o.sessions[i][field]) continue;
    const s = JSON.parse(JSON.stringify(o.sessions)); delete s[i][field];
    const d = compare(o, s).diffs; assert.equal(d.length, 1, o.sessions[i].id + ' ' + field); assert.equal(d[0].id, o.sessions[i].id); found++;
  }
  assert.equal(found, o.sessions.length * 2 + c.takeOver.workedOut);
});

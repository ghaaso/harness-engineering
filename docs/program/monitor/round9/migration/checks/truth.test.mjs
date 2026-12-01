// Tests of C-090 (truth.mjs) and the first-page oracle (first-page-oracle.mjs), fp-F1a. Plain Node: node --test truth.test.mjs
// FM-01.breakit: the judge is run on outputs that draw each planted case as fact, and on today's reader, and must find each lie.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { HERE } from './lib.mjs';
import { makePlanted, PLANTED, readerLies, statementLies, known, starterName, truthCheck, check } from './truth.mjs';
import { runOracle, pointScripts, JS, SOURCES, factsBySession } from './first-page-oracle.mjs';

const made = [], tmp = () => { const d = fs.mkdtempSync(path.join(os.tmpdir(), 'truth-test-')); made.push(d); return d; };
after(() => { for (const d of made) fs.rmSync(d, { recursive: true, force: true }); });
const s8 = (id) => id.slice(0, 8), P = PLANTED;
let oracle = null;
function theOracle() {                                                // the approved picture's scripts on the planted fixture, once
  if (oracle) return oracle;
  const root = tmp(); makePlanted({ out: path.join(root, 'fx') });
  oracle = runOracle({ fixture: path.join(root, 'fx'), out: path.join(root, 'oracle') }); return oracle;
}
// a reader output that tells only what it knows, made from the oracle's facts (the form the Rust reader is asked for)
function truthful() {
  const sessions = theOracle().facts.sessions.map((s) => ({ id: s.id,
    starter: s.starter.how === 'not known' ? { how: 'not known', why: s.starter.record } : { how: 'recorded', value: s.starter.kind === 'you' ? 'you' : { session: s.starter.by }, place: s.starter.record },
    status: s.status.how === 'not known' ? { how: 'not known', why: s.status.record } : s.status.how === 'recorded' ? { how: 'recorded', value: s.status.word, place: s.status.record } : { how: 'worked out', value: s.status.word, rule: s.status.rule } }));
  return { sessions };
}
const withSession = (data, id, fn) => ({ sessions: data.sessions.map((s) => (s.id === s8(id) ? fn(structuredClone(s)) : s)) });

test('the oracle on the planted fixture: the approved picture\'s rules give each planted case as not known, and the hidden starter as recorded', () => {
  const f = factsBySession(theOracle().facts);
  assert.equal(f.get(s8(P.K1)).starter.how, 'not known');
  assert.deepEqual([f.get(s8(P.P2)).starter.how, f.get(s8(P.P2)).starter.by], ['recorded', s8(P.H2)]);
  assert.equal(f.get(s8(P.H2)).today, false);                                                       // not on show today
  assert.equal(f.get(s8(P.G)).starter.how, 'not known');
  assert.equal(f.get(s8(P.H4)).status.how, 'not known');
  assert.deepEqual([f.get(s8(P.Y1)).starter.kind, f.get(s8(P.Y1)).starter.how], ['you', 'recorded']);
});

test('the oracle refuses a script that is not the approved picture\'s, and a fixture inside the repository', () => {
  const d = tmp(); for (const n of Object.keys(SOURCES)) fs.copyFileSync(path.join(JS, n), path.join(d, n));
  fs.appendFileSync(path.join(d, 'build.mjs'), '\n// changed\n');
  assert.throws(() => pointScripts(d, { folder: 'x', profile: 'y', day0: 0 }), /not the approved picture/);
  assert.throws(() => runOracle({ fixture: theOracle().run.fixture, out: path.join(HERE, 'work', 'no-oracle-here') }), /outside the repository/);
});

test('C-090 passes an output that tells only what it knows', () => {
  assert.deepEqual(readerLies(truthful()), []);
});

test('FM-01.breakit: each planted case drawn as fact fails, alone', () => {
  const T = truthful();
  const breaks = {
    'parent not known': withSession(T, P.K1, (s) => ({ ...s, starter: { how: 'recorded', value: 'you', place: 'made up' } })),
    'parent hidden': withSession(T, P.P2, (s) => ({ ...s, starter: { how: 'worked out', value: { session: s8(P.H2) }, rule: 'a guess' } })),
    'parent guessed': withSession(T, P.G, (s) => ({ ...s, starter: { how: 'recorded', value: { session: s8(P.GB) }, place: 'the same title within 60 s' } })),
    'status not known': withSession(T, P.H4, (s) => ({ ...s, status: { how: 'worked out', value: 'abandoned', rule: 'left unfinished' } })),
  };
  for (const [name, data] of Object.entries(breaks)) { const l = readerLies(data); assert.equal(l.length, 1, name + ': ' + l.join('; ')); assert.match(l[0], new RegExp('^' + name)); }
  const gone = { sessions: T.sessions.filter((s) => s.id !== s8(P.H4)) };
  assert.match(readerLies(gone).join(';'), /status not known: e8e8e8e8 is not in the output/);
  const noRule = withSession(T, P.Y1, (s) => ({ ...s, status: { how: 'worked out', value: 'abandoned' } }));
  assert.match(readerLies(noRule).join(';'), /without their place or rule/);
  const bare = withSession(T, P.Y1, (s) => ({ ...s, starter: undefined, parent: null }));       // today's shape: a line from him with no how
  assert.match(readerLies(bare).join(';'), /no how \(drawn as fact\)/);
});

test('the Known forms serde gives are read alike; a starter names him or a session', () => {
  assert.equal(known({ NotKnown: { why: 'no record' } }).how, 'not known');
  assert.deepEqual([known({ Recorded: { value: 'you', place: 'first message' } }).how, known({ Recorded: { value: 'you', place: 'first message' } }).record], ['recorded', 'first message']);
  assert.equal(known({ kind: 'WorkedOut', value: 'quiet', rule: 'JustStopped' }).how, 'worked out');
  assert.equal(known({ how: 'not_known', why: 'x' }).how, 'not known');
  assert.equal(known('quiet').how, null);
  assert.equal(starterName({ You: null }), 'you'); assert.equal(starterName({ Session: { id: P.H2 } }), s8(P.H2)); assert.equal(starterName('local_' + P.X), s8(P.X));
  const T = truthful(), ext = withSession(T, P.G, (s) => ({ ...s, starter: { Recorded: { value: { session: s8(P.GA) }, place: 'x' } } }));
  assert.match(readerLies(ext).join(';'), /parent guessed/);
});

test('the page half: every statement needs its how and record; a planted case drawn as fact fails', () => {
  const ok = [{ text: 'You started this', how: 'recorded', record: 'first message typed by you', about: { session: s8(P.Y1), fact: 'starter', value: 'you' } },
    { text: 'Started by: not known', how: 'not known', record: 'no launch record', about: { session: s8(P.G), fact: 'starter' } },
    { text: 'Status: not known', how: 'not known', record: 'no record to tell', about: { session: s8(P.H4), fact: 'status' } }];
  assert.deepEqual(statementLies(ok), []);
  assert.equal(statementLies([...ok, { text: 'finished', how: 'worked out' }]).length, 1);
  assert.match(statementLies([...ok, { text: 'Started by Planted: twin starter two', how: 'recorded', record: 'title', about: { session: s8(P.G), fact: 'line', value: s8(P.GB) } }]).join(';'), /parent guessed/);
  assert.match(statementLies(null).join(';'), /no list of statements/);
});

test('C-090 on today\'s reader fails on all four planted cases (made to fail on purpose first)', async () => {
  const r = await truthCheck({ target: 'today', opts: {} });
  assert.equal(r.pass, false);
  for (const name of ['parent not known', 'parent hidden', 'parent guessed', 'status not known']) assert.match(r.value, new RegExp(name));
  assert.equal(check.id, 'C-090');
});

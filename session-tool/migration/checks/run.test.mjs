// Tests of the floor checks runner: node --test docs/program/monitor/round9/migration/checks/run.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { HERE } from './lib.mjs';
import { compareData, waitDiff } from './data.mjs';

const RUN = path.join(HERE, 'run.mjs');
const node = (args, env = {}) => spawnSync(process.execPath, [RUN, ...args], { encoding: 'utf8', env: { ...process.env, ...env } });
const listed = () => node(['--list']).stdout.split('\n').filter(Boolean).map((l) => l.split(/\s+/)[0]);

test('--list covers every C-id of CHECKS.md', () => {
  const text = fs.readFileSync(path.join(HERE, '..', 'CHECKS.md'), 'utf8'), ids = new Set([...text.matchAll(/\*\*(C-\d{3})\b/g)].map((m) => m[1]).concat([...text.matchAll(/^\| (C-\d{3}) \|/gm)].map((m) => m[1])));
  assert.ok(ids.size >= 50, 'parsed ' + ids.size + ' ids');
  const have = new Set(listed());
  assert.deepEqual([...ids].filter((i) => !have.has(i)), []);
});

test('--list covers every FM-nn of FAILURE-MODES.md and every FM-nn.name it names', () => {
  const text = fs.readFileSync(path.join(HERE, '..', 'FAILURE-MODES.md'), 'utf8'), have = listed();
  const heads = [...text.matchAll(/^### (FM-\d\d)\b/gm)].map((m) => m[1]), subs = [...new Set([...text.matchAll(/`(FM-\d\d\.[a-z]+)`/g)].map((m) => m[1]))];
  assert.ok(heads.length >= 36, 'parsed ' + heads.length + ' entries');
  assert.deepEqual(heads.filter((h) => !have.some((x) => x.startsWith(h + '.'))), []);
  assert.deepEqual(subs.filter((s) => !have.includes(s)), []);
});

test('a failing check gives exit 1 and its line; a passing one exits 0', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-test-')), mod = path.join(dir, 'extra.mjs');
  fs.writeFileSync(mod, "export const checks = [{ id: 'T-fail', levels: [1], floor: '0 broken', run: () => ({ value: '2 broken', pass: false }) }, { id: 'T-pass', levels: [1], floor: '0 broken', run: () => ({ value: '0 broken', pass: true }) }];\n");
  const bad = node(['--only', 'T-fail,T-pass', '--extra', mod]);
  assert.equal(bad.status, 1);
  assert.match(bad.stdout, /^FAIL T-fail floor 0 broken found 2 broken$/m);
  assert.doesNotMatch(bad.stdout, /FAIL T-pass/);
  const good = node(['--only', 'T-pass', '--extra', mod]);
  assert.equal(good.status, 0);
});

test('a missing tool fails, it does not pass or skip', () => {
  const lone = path.dirname(process.execPath);                              // a PATH that holds node only: no cargo, no rustc
  const r = node(['--level', '1', '--only', 'FM-base.fmt,FM-07.preflight'], { PATH: lone, Path: lone });
  assert.equal(r.status, 1);
  assert.match(r.stdout, /FAIL FM-base\.fmt .*did not run \(not installed: cargo/);
  assert.match(r.stdout, /FAIL FM-07\.preflight .*not installed: rustc/);
});

test('the Rust program not built fails the page and data checks', () => {
  // C-030: a reader that is truly not built (--reader at a program in a fresh empty folder), so the case holds whatever
  // targets.json names. C-001: --targets at a file whose build entry is empty (step 0.4, folded): targets.json now names
  // real builds, so the case no longer depends on it.
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-nobuild-')), missing = path.join(dir, 'not-built', 'reader.exe'), tf = path.join(dir, 'targets.json');
  fs.writeFileSync(tf, JSON.stringify({ today: { port: 7419 }, build: {} }));
  assert.ok(!fs.existsSync(missing));
  const r = node(['--level', '1', '--only', 'C-001,C-030', '--targets', tf, '--reader', '"' + missing + '" --now {now} --home "{home}" --repo "{repo}" --logs "{logs}"']);
  assert.equal(r.status, 1);
  assert.match(r.stdout, /FAIL C-001 .*not built/);
  assert.match(r.stdout, /FAIL C-030 .*did not run \(the Rust reader did not run/);
  const gone = node(['--only', 'C-001', '--targets', path.join(dir, 'no-such.json')]);   // a --targets file that is not there fails
  assert.equal(gone.status, 1); assert.match(gone.stdout, /FAIL --targets .*no file at/);
});

test('an unknown id fails', () => { const r = node(['--only', 'C-999']); assert.equal(r.status, 1); assert.match(r.stdout, /FAIL C-999/); });

test('person checks are listed as a reminder and do not change the exit code', () => {
  const r = node(['--level', '1', '--only', 'C-060']);
  assert.equal(r.status, 0); assert.match(r.stdout, /PENDING \(by a person\) C-060/);
  assert.equal(node(['--level', '1', '--only', 'C-060', '--gate']).status, 1);
});

test('the 88 layouts run clean (C-020 at level 1)', () => { const r = node(['--level', '1', '--only', 'C-020']); assert.equal(r.status, 0, r.stdout); });

const today = { baseMs: 1, replayStart: 5, replayEnd: 9, parts: ['a', 'b'], owner: { messages: [1, 2], away: [] }, week: { x: 1 }, madeMs: 5,
  sessions: [{ id: 's1', tag: 'BR1', start: 1.5, tokens: [[15, 100]], tokensTotal: 100, helpers: [{ id: 'h1', kind: 'build', parts: ['kind:build'] }] }],
  events: [{ session: 's1', part: 'hook:x', result: 'passed', ms: 10, helper: null }, { session: 's1', part: 'hook:y', result: 'failed', kind: 'hookfail', ms: 20 }],
  waiting: [{ session: 's1', from: 3, to: 4, question: 'q?', dummy: false }] };
const clone = () => JSON.parse(JSON.stringify(today));

test('the data comparison passes on equal data and on more data', () => {
  assert.deepEqual(compareData(today, clone()).missing, []);
  const more = clone(); more.sessions.push({ id: 's2' }); more.events.push({ session: 's2', part: 'hook:z', result: 'passed', ms: 30 }); more.sessions[0].helpers[0].parts.push('extra'); more.sessions[0].extra = 1; more.events[0].helper = 'h1'; more.week = null; more.madeMs = 99;
  const c = compareData(today, more); assert.deepEqual(c.missing, []); assert.equal(c.extras, 1);
});

test('the data comparison fails when one fact is missing or different (the break-it test)', () => {
  const cut = (f) => { const b = clone(); f(b); return compareData(today, b); };
  assert.ok(cut((b) => b.sessions.pop()).missing.length);
  assert.ok(cut((b) => b.events.pop()).missing.length);
  assert.ok(cut((b) => { b.sessions[0].start = 1.6; }).missing.length);
  assert.ok(cut((b) => { b.sessions[0].tokens[0][1] = 102; }).missing.length);
  assert.ok(cut((b) => { b.sessions[0].helpers = []; }).missing.length);
  assert.ok(cut((b) => { b.owner.messages = [1]; }).missing.length);
  assert.ok(cut((b) => { b.parts = ['a']; }).missing.length);
  assert.ok(cut((b) => { delete b.replayEnd; }).missing.length);
  assert.equal(compareData(today, (() => { const b = clone(); b.sessions[0].tokens[0][1] = 101; return b; })()).missing.length, 0, 'within 1 token passes');
});

test('who waits: an extra wait fails and a missing wait fails', () => {
  const b = clone(); assert.deepEqual(waitDiff(today, b), []);
  b.waiting.push({ ...b.waiting[0], from: 9 }); assert.ok(waitDiff(today, b).some((x) => x.startsWith('extra')));
  b.waiting = []; assert.ok(waitDiff(today, b).some((x) => x.startsWith('missing')));
  const d = clone(); d.waiting[0].dummy = true; assert.ok(waitDiff(today, d).length);
});

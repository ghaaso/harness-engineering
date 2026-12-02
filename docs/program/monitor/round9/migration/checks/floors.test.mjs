// Break-it tests of step 0.4: the owner's corrected floors (r57-0083, floors.mjs), the added-lines checks on untracked files
// (FM-02.allow, FM-03.grep and the others) and FM-02.count. Each feeds a made-up failing case and wants a failure.
//   node --test docs/program/monitor/round9/migration/checks/floors.test.mjs
// The page break-it tests (a broken page served to Edge, one per page check) are not here: README.md, "Written by step 0.4".
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { sides, runsOf, timesFloor, framesFloor, sweepsFloor, memoryFloor } from './floors.mjs';
import { addedIn, STUB_RE, countTests, testsFloor, parseAllow, rustCode } from './fm.mjs';

test('timing: the median of five no slower than the slowest of today\'s five; slower, or a run lost, fails', () => {
  assert.equal(timesFloor([300, 310, 320, 900, 950], [290, 300, 330, 340, 345]).pass, true);
  assert.equal(timesFloor([346, 350, 360, 300, 310], [290, 300, 330, 340, 345]).pass, false);
  assert.equal(timesFloor([300, null, 300, 300, 300], [400, 400, 400, 400, 400]).pass, false);
  const self = [345, 220, 300, 310, 280]; assert.equal(timesFloor(self, self).pass, true);   // today against itself holds
});
test('frames: a slower frame, more frames over 34 ms or more missed refreshes than today fails', () => {
  const p = (slowest, over34, frames, ms = 9000) => ({ slowest, over34, frames, ms });
  const today = [p(16.8, 0, 538), p(33.4, 0, 537), p(16.9, 0, 539)];
  assert.equal(framesFloor([p(16.7, 0, 539), p(16.8, 0, 539), p(40, 1, 520)], today).pass, true);
  assert.equal(framesFloor([p(45, 0, 538), p(46, 0, 538), p(16, 0, 538)], today).pass, false);
  assert.equal(framesFloor([p(30, 2, 538), p(30, 1, 538), p(30, 0, 538)], today).pass, false);
  assert.equal(framesFloor([p(16, 0, 500), p(16, 0, 510), p(16, 0, 539)], today).pass, false);
  assert.equal(framesFloor(today, today).pass, true);
  assert.equal(sweepsFloor([{ slowest: 50, over34: 3 }, { slowest: 50, over34: 3 }, { slowest: 16, over34: 0 }], [{ slowest: 17, over34: 0 }, { slowest: 33, over34: 1 }, { slowest: 17, over34: 0 }]).pass, false);
});
test('memory: a median or a largest working set above today\'s largest fails', () => {
  const MB = 1048576, today = [400, 410, 420].map((x) => x * MB);
  assert.equal(memoryFloor([400, 405, 420].map((x) => x * MB), today).pass, true);
  assert.equal(memoryFloor([400, 405, 421].map((x) => x * MB), today).pass, false);
});
test('sides: the build against today in the same run; today against itself; a broken today against a clean one', () => {
  assert.equal(sides({ target: 'today' }).same, true);
  const b = sides({ target: 'build', inject: null }); assert.equal(b.same, false); assert.equal(b.ref.target, 'today');
  const k = sides({ target: 'today', inject: 'x' }); assert.equal(k.same, false); assert.equal(k.ref.inject, null);
  assert.equal(runsOf({}), 5); assert.equal(runsOf({ testRuns: 2 }), 2); assert.equal(runsOf({ testRuns: 9 }), 5);
});
test('added lines: an untracked .rs with todo!() is found (FM-03); a line of the allow list is not', () => {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-untracked-')), g = (a) => spawnSync('git', a, { cwd: d, encoding: 'utf8' });
  g(['init', '-q']); fs.mkdirSync(path.join(d, 'rust', 'crates', 'reader', 'src'), { recursive: true });
  fs.writeFileSync(path.join(d, 'rust', 'crates', 'reader', 'src', 'lib.rs'), 'pub fn read() -> u8 {\n    todo!()\n}\n#[allow(dead_code)]\nfn x() {}\n');
  const EMPTY = '4b825dc642cb6eb9a060e54bf8d69288fbee4904';                 // the empty tree: nothing at BASE
  assert.equal(addedIn({ cwd: d, dir: 'rust', base: EMPTY, re: STUB_RE }).length, 1);
  assert.equal(addedIn({ cwd: d, dir: 'rust', base: EMPTY, re: /#!?\[(allow|expect)\(/ }).length, 1);
  assert.equal(addedIn({ cwd: d, dir: 'rust', base: EMPTY, re: /#!?\[(allow|expect)\(/, allow: ['#[allow(dead_code)]'] }).length, 0);
  fs.rmSync(d, { recursive: true, force: true });
});
test('FM-02.count: a test removed from a checks file or a crate fails; more passes', () => {
  const H = 'docs/program/monitor/round9/migration/checks/', R = 'docs/program/monitor/round9/rust/crates/reader/src/';
  const base = countTests([{ path: H + 'a.test.mjs', text: "test('a', () => {});\ntest('b', () => {});\ntest.skip('c', () => {});" }, { path: R + 'lib.rs', text: '#[test]\nfn a() {}\n    #[test]\nfn b() {}\n// #[test]' }]);
  assert.deepEqual(base, { 'checks a.test.mjs': 2, 'crate reader': 2 });
  assert.equal(testsFloor({ 'checks a.test.mjs': 2, 'crate reader': 3 }, base).pass, true);
  assert.equal(testsFloor({ 'checks a.test.mjs': 1, 'crate reader': 2 }, base).pass, false);
  assert.equal(testsFloor({ 'checks a.test.mjs': 2 }, base).pass, false);
  assert.equal(testsFloor({ 'checks a.test.mjs': 2, 'crate reader': 2 }, base, { 'crate picture': 1 }).pass, false);
});
// l2-fix-fm-scans (owner r58-0054, item d): the added-lines checks read what their rules name.
test('added lines: only .rs files are read; an allow entry passes the equal line only; with code, comments and literals are not the keyword', () => {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-scope-')), g = (a) => spawnSync('git', a, { cwd: d, encoding: 'utf8' }), src = path.join(d, 'rust', 'src');
  g(['init', '-q']); g(['config', 'user.email', 'x@x']); g(['config', 'user.name', 'x']); fs.mkdirSync(src, { recursive: true });
  fs.writeFileSync(path.join(src, 'a.rs'), 'fn a() {}\n'); g(['add', '.']); g(['commit', '-q', '-m', 'base']); const base = g(['rev-parse', 'HEAD']).stdout.trim();
  fs.writeFileSync(path.join(src, 'a.rs'), 'fn a() {}\n// unsafe is not used here\nconst P: &str = "script-src \'wasm-unsafe-eval\'";\nlet s = r#"an "unsafe" word"#;\nlet n = it.skip(1);\nunsafe { x() }\n');
  fs.writeFileSync(path.join(src, 'words.txt'), 'todo!\nunsafe\n.skip(\n');                  // not Rust code: not read
  const U = /\bunsafe\b/;
  assert.deepEqual(addedIn({ cwd: d, dir: 'rust', base, re: U }).map((h) => h.line), [2, 3, 4, 6]);
  assert.deepEqual(addedIn({ cwd: d, dir: 'rust', base, re: U, code: true }).map((h) => h.file + ':' + h.line), ['rust/src/a.rs:6']);
  assert.equal(addedIn({ cwd: d, dir: 'rust', base, re: STUB_RE }).length, 0);
  assert.equal(addedIn({ cwd: d, dir: 'rust', base, re: /\.skip\(/, allow: ['skip(1)'] }).length, 1);   // a part of the line is not the line
  assert.equal(addedIn({ cwd: d, dir: 'rust', base, re: /\.skip\(/, allow: ['let n = it.skip(1);'] }).length, 0);
  fs.rmSync(d, { recursive: true, force: true });
});
test('allow list: reason lines ("# ...") are not entries; a Rust attribute line is', () => {
  assert.deepEqual(parseAllow('# why\n#[allow(dead_code)]\n#\n  x.skip(1);  \n\n'), ['#[allow(dead_code)]', 'x.skip(1);']);
});
test('rustCode: comments, strings, raw and byte strings and chars are blanked; lifetimes and code stay; offsets kept', () => {
  const s = "fn f<'a>(x: &'a str) { /* unsafe /* nested */ */ let c = '\"'; let b = b\"unsafe\"; unsafe {} }";
  const c = rustCode(s); assert.equal(c.length, s.length); assert.equal((c.match(/\bunsafe\b/g) || []).length, 1); assert.match(c, /fn f<'a>\(x: &'a str\)/);
  assert.equal(rustCode('let q = "a\\"unsafe";\nunsafe'), 'let q = ' + ' '.repeat(11) + ';\nunsafe');
});

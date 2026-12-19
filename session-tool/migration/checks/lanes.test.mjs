// Tests of the build's side lane (lanes.mjs, step 5.0):  node --test docs/program/monitor/round9/migration/checks/lanes.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { under, sideRefusal, marks, sideClaim, sideStart, sideDone, sideFence, CARGO_IDS, COMPANION } from './lanes.mjs';

const tmp = () => { const d = fs.mkdtempSync(path.join(os.tmpdir(), 'lanes-test-')); fs.mkdirSync(path.join(d, 'took')); return d; };

test('a file is under its folder; a sibling folder whose name starts the same is not', () => {
  assert.equal(under('C:/rust-work/target/release/session-tool.exe', 'C:\\rust-work\\target'), true);
  assert.equal(under('c:\\Rust-Work\\TARGET\\x.exe', 'C:/rust-work/target/'), true);
  assert.equal(under('C:/rust-work/target-l2-fix-layout/release/session-tool.exe', 'C:/rust-work/target'), false);
});

test('the side lane is refused when any file of the build entry lies in cargo\'s target folder', () => {
  const build = { exe: 'C:/rust-work/target-l2-fix-layout/release/session-tool.exe', readerCmd: '"C:/rust-work/target/release/reader.exe" --now {now}', debugPort: 9342, args: [] };
  assert.match(sideRefusal(build, 'C:/rust-work/target'), /build\.readerCmd lie in cargo's target folder/);
  assert.equal(sideRefusal({ ...build, readerCmd: '"C:/rust-work/target-l2-fix-layout/release/reader.exe"' }, 'C:/rust-work/target'), null);
  assert.match(sideRefusal({ ...build, liveArgs: ['--front', 'C:/rust-work/target/front'] }, 'C:/rust-work/target'), /build\.liveArgs/);
  assert.match(sideRefusal(build, null), /no target folder/);
});

test('the side unit holds cargo checks only, and C-044 is its companion', () => {
  assert.ok(CARGO_IDS.every((id) => id.startsWith('FM-')));
  assert.equal(COMPANION, 'C-044');
});

test('a side lane claims only after lane 1 has started C-044', async () => {
  const d = tmp(); setTimeout(() => sideStart(d), 50);
  assert.equal(await sideClaim(d, 'side-a', 5, 10), true);
  assert.equal(fs.readFileSync(marks(d).claim, 'utf8'), 'side-a');
  assert.equal(await sideClaim(d, 'side-b', 1, 10), false);   // one claim only
});

test('a side lane never claims once lane 1 is past C-044, nor when lane 1 never starts', async () => {
  const d = tmp(); sideStart(d); fs.writeFileSync(marks(d).past, '1');
  assert.equal(await sideClaim(d, 'side-a', 1, 10), false);
  assert.equal(fs.existsSync(marks(d).claim), false);
  const e = tmp(); assert.equal(await sideClaim(e, 'side-a', 0.1, 10), false);
});

test('lane 1, past C-044, waits for a running side unit and stops waiting when it is done', async () => {
  const d = tmp(); sideStart(d); assert.equal(await sideClaim(d, 'side-a', 1, 10), true);
  let ended = false; setTimeout(() => { ended = true; sideDone(d); }, 150);
  await sideFence(d, () => true, 5, 10);
  assert.equal(ended, true);
  assert.equal(fs.existsSync(marks(d).past), true);
});

test('lane 1 does not wait for a side lane that has left its slot, nor when nothing was claimed', async () => {
  const d = tmp(); sideStart(d); assert.equal(await sideClaim(d, 'side-a', 1, 10), true);
  const t0 = Date.now(); await sideFence(d, () => false, 5, 10); assert.ok(Date.now() - t0 < 1000);
  const e = tmp(); const t1 = Date.now(); await sideFence(e, () => true, 5, 10); assert.ok(Date.now() - t1 < 1000);
});

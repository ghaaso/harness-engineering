// Tests of C-041 (a)'s decision, a hook line to the event (floors.mjs lineFloor; tr-U14, owner records r58-1010, r58-1014):
//   node --test docs/program/monitor/round9/migration/checks/hook-line.test.mjs
// The floor is the line the design of tr-U2 set for itself (a hook line within 20 ms), not today's tool's 3 ms and not a
// measured value with a margin. The samples: tr-U12's run of the build (7 ms), the build before tr-U2 with its 2 ms poll
// (9 to 16 ms, phaseA-data.md), and a polling design of 100 ms (each run's worst of 12 lines near 100 ms).
import test from 'node:test';
import assert from 'node:assert/strict';
import { lineFloor, HOOK_LINE_MS } from './floors.mjs';

test('the line is the design\'s 20 ms', () => { assert.equal(HOOK_LINE_MS, 20); });
test('a median of 7 ms, tr-U12\'s figure (the five values made up around it), passes; it failed the old floor of 3 ms', () => {
  const r = lineFloor([7, 6, 7, 8, 7]);
  assert.equal(r.pass, true); assert.equal(r.median, 7); assert.match(r.text, /design's line 20 ms/);
});
test('a polling design of 100 ms fails', () => {
  assert.equal(lineFloor([96, 99, 88, 100, 94]).pass, false);
  // even a run of five whose best poll phases fell luckily: three of five worsts near the poll period
  assert.equal(lineFloor([12, 15, 91, 97, 99]).pass, false);
});
test('20 ms itself passes, just over fails; the median of five decides', () => {
  assert.equal(lineFloor([20, 20, 20, 20, 20]).pass, true);
  assert.equal(lineFloor([20.1, 20.1, 20.1, 5, 5]).pass, false);
  assert.equal(lineFloor([5, 6, 7, 300, 400]).pass, true);
});
test('a run that did not finish, or no runs, fails', () => {
  assert.equal(lineFloor([7, null, 7, 7, 7]).pass, false);
  assert.equal(lineFloor([]).pass, false);
  assert.equal(lineFloor([7, NaN, 7]).pass, false);
});

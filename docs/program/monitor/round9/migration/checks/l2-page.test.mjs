// Oracle tests of unit l2-checks-3 (l2-page.mjs), the parts that run without a page. Expected values are written from the
// floors of FAILURE-MODES.md (FM-15: at most 3 a frame; FM-29: equal to a fresh instance; FM-04: -0, NaN), never taken from
// the code under test. The page bodies and the damaged-copy runs are proved by runs P1, G2 and G4 of
// research-tree/build/rust-plan/_page-runs.md. On the skeleton's empty bodies every test fails.
// Run: node --test docs/program/monitor/round9/migration/checks/l2-page.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { ROOT } from './lib.mjs';
import { mostCallsInFrame, sameDrawList, damagedCopy, dropOne } from './l2-page.mjs';

test('calls in a frame: from a running count, and from per-frame counts', () => {
  assert.equal(mostCallsInFrame([0, 3, 6, 10, 13]), 4);
  assert.equal(mostCallsInFrame([5, 7, 9, 11]), 2);
  assert.equal(mostCallsInFrame([{ lastFrame: 1 }, { lastFrame: 3 }, { lastFrame: 2 }]), 3);
  assert.equal(mostCallsInFrame([]), 0);
});

test('draw lists: equal, a number differs, a string differs, NaN equals NaN, -0 differs from 0', () => {
  const a = { nums: [1, 2.5, NaN], strings: ['BR1', 'refused'] };
  assert.deepEqual(sameDrawList(a, { nums: [1, 2.5, NaN], strings: ['BR1', 'refused'] }), { equal: true, firstDiff: -1 });
  assert.deepEqual(sameDrawList(a, { nums: [1, 2.6, NaN], strings: ['BR1', 'refused'] }), { equal: false, firstDiff: 1 });
  assert.deepEqual(sameDrawList(a, { nums: [1, 2.5, NaN], strings: ['BR1', 'allowed'] }), { equal: false, firstDiff: 4 });
  assert.equal(sameDrawList({ nums: [0], strings: [] }, { nums: [-0], strings: [] }).equal, false);
  assert.equal(sameDrawList(a, { nums: [], strings: [] }).equal, false);
});

test('a damaged copy: one script injected into the copy, the original unchanged, no copy inside the repository', () => {
  const front = fs.mkdtempSync(path.join(os.tmpdir(), 'l2-front-')), page = '<!doctype html><script src="glue.js"></script>';
  fs.writeFileSync(path.join(front, 'index.html'), page); fs.writeFileSync(path.join(front, 'glue.js'), 'window.__wasmCalls=0;');
  for (const kind of ['calls', 'stale']) {
    const out = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'l2-dmg-')), kind), r = damagedCopy(front, kind, out);
    assert.equal(r.dir, out);
    assert.ok(r.injected && fs.existsSync(path.join(out, r.injected)));
    assert.ok(fs.readFileSync(path.join(out, 'index.html'), 'utf8').includes(r.injected));
    assert.equal(fs.readFileSync(path.join(out, 'glue.js'), 'utf8'), 'window.__wasmCalls=0;');
  }
  assert.equal(fs.readFileSync(path.join(front, 'index.html'), 'utf8'), page);
  assert.deepEqual(fs.readdirSync(front).sort(), ['glue.js', 'index.html']);
  assert.throws(() => damagedCopy(front, 'calls', path.join(ROOT, 'docs', 'l2-damaged')));
  assert.throws(() => damagedCopy(front, 'other', path.join(os.tmpdir(), 'l2-dmg-other-' + process.pid)));
});

test('drop one: exactly one element of the first non-empty set is removed and named', () => {
  const sets = [[], ['node BR1', 'label x'], ['node T7']], r = dropOne(sets);
  assert.equal(r.dropped, '1: node BR1');
  assert.deepEqual(r.sets, [[], ['label x'], ['node T7']]);
  assert.deepEqual(sets, [[], ['node BR1', 'label x'], ['node T7']]);
});

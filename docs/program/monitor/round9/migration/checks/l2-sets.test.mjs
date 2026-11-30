// Oracle tests of unit l2-checks-1 (l2-sets.mjs). The expected values come from the JavaScript (layouts.mjs, run here) or from
// the rules of setOf() written out by hand; none from the code under test. On the skeleton's empty bodies every test fails.
// Run: node --test docs/program/monitor/round9/migration/checks/l2-sets.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { HERE } from './lib.mjs';
import { layoutInputs, opsOfJsLayout, elementsOfOps, missingElements, cleanOf, timeLayouts } from './l2-sets.mjs';

const js = (flag) => {
  const r = spawnSync(process.execPath, [path.join(HERE, 'layouts.mjs'), flag], { encoding: 'utf8', timeout: 140e3, maxBuffer: 256 * 1024 * 1024 });
  return JSON.parse(r.stdout.split('\n').find((l) => l.startsWith('[') || l.startsWith('{')));
};

test('the 88 configurations are those of layouts.mjs, in its order', () => {
  const want = js('--configs').configs, got = layoutInputs().configs;
  assert.equal(want.length, 88);
  assert.deepEqual(got, want);
});

test('the JavaScript layouts reduced to ops give exactly the sets of layouts.mjs --sets', () => {
  const want = js('--sets'), I = layoutInputs();
  assert.equal(I.configs.length, want.length);
  I.configs.forEach((c, i) => {
    const got = elementsOfOps(opsOfJsLayout(I.layoutPicture(I.D, I.cfgOf(c), I.approx)));
    assert.deepEqual([...got].sort(), [...want[i]].sort(), 'layout ' + i);
  });
});

test('ops follow the rules of setOf (written out by hand)', () => {
  const ops = [
    { op: 'node', key: 'BR1' }, { op: 'mark', key: 'BR1', ev: 'tool|Bash' }, { op: 'text', key: 'BR1', text: '+3' },
    { op: 'node', key: 'fold:docs' }, { op: 'text', key: 'fold:docs', text: '12 files' },
    { op: 'line', stroke: '#c00', dash: true, arrow: true }, { op: 'line', stroke: '#c00', dash: true, arrow: true },
    { op: 'line', stroke: '#888', dash: false, arrow: false }, { op: 'text', key: '', text: 'refused' },
  ];
  assert.deepEqual([...elementsOfOps(ops)].sort(), ['fold BR1 3', 'fold fold:docs 12', 'label +3', 'label 12 files', 'label refused',
    'line #888|solid|plain 1', 'line #c00|dash|arrow 1', 'line #c00|dash|arrow 2', 'mark tool|Bash', 'node BR1', 'node fold:docs'].sort());
});

test('break-it: one element removed is found, a missing second line of a class is found, extras pass', () => {
  const a = [['node BR1', 'label x', 'line #c00|dash|arrow 1', 'line #c00|dash|arrow 2'], ['node T7']];
  assert.deepEqual(missingElements(a, [['node BR1', 'label x', 'line #c00|dash|arrow 1', 'line #c00|dash|arrow 2'], []]), ['1: node T7']);
  assert.deepEqual(missingElements(a, [['node BR1', 'label x', 'line #c00|dash|arrow 1'], ['node T7']]), ['0: line #c00|dash|arrow 2']);
  assert.deepEqual(missingElements(a, [[...a[0], 'label extra'], ['node T7', 'node UX']]), []);
  const sets = js('--sets'); let found = 0;
  sets.forEach((s, i) => { if (!s.length) return; const w = sets.map((x) => [...x]); w[i] = s.slice(1); if (missingElements(sets, w).length === 1) found++; });
  assert.equal(found, sets.filter((s) => s.length).length);
});

test('C-020 at level 2: a throw, a NaN or a layout wider than its width + 4 is not clean', () => {
  const cfg = { maxW: 816 };
  assert.equal(cleanOf(cfg, { error: null, width: 818, numbers: [1, 2] }).clean, true);
  assert.equal(cleanOf(cfg, { error: null, width: 821, numbers: [1, 2] }).clean, false);
  assert.equal(cleanOf(cfg, { error: null, width: 800, numbers: [1, NaN] }).clean, false);
  assert.equal(cleanOf(cfg, { error: 'RuntimeError: unreachable', width: 0, numbers: [] }).clean, false);
});

test('layout time: one entry per configuration, median within slowest, a slow configuration shows', () => {
  const spin = (ms) => { const end = performance.now() + ms; while (performance.now() < end); };
  const configs = [{ ms: 0 }, { ms: 3 }, { ms: 0 }];
  const t = timeLayouts((c) => spin(c.ms), configs, 5);
  assert.equal(t.runs, 5);
  assert.equal(t.perConfig.length, 3);
  for (const p of t.perConfig) assert.ok(p.median <= p.slowest);
  assert.ok(t.perConfig[1].median >= 3 && t.perConfig[1].median > t.perConfig[0].median);
  assert.ok(t.total.median >= 3 && t.total.median <= t.total.slowest);
});

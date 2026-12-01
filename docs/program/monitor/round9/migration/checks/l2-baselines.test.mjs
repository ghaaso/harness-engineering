// Oracle tests of unit l2-checks-2 (l2-baselines.mjs). Expected values: hashes computed here with node:crypto, the parse of
// FM-01.oracle (fm.mjs) copied as it is, and layouts.mjs's own output. On the skeleton's empty bodies every test fails.
// framesToday is a page run: its proof is run B2 of research-tree/build/rust-plan/_page-runs.md, not a test here.
// Run: node --test docs/program/monitor/round9/migration/checks/l2-baselines.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import crypto from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { HERE, TOOL } from './lib.mjs';
import { freeze, oracleLine, addOracleLine, setsRecord } from './l2-baselines.mjs';

const tmp = () => fs.mkdtempSync(path.join(os.tmpdir(), 'l2-baselines-'));
const hash = (f) => crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex');

test('freeze writes once and refuses to replace', () => {
  const d = tmp(), r = freeze(d, 'x.json', { a: 1 });
  assert.equal(r.file, path.join(d, 'x.json'));
  assert.deepEqual(JSON.parse(fs.readFileSync(r.file, 'utf8')), { a: 1 });
  assert.equal(r.sha256, hash(r.file));
  assert.throws(() => freeze(d, 'x.json', { a: 2 }));
  assert.deepEqual(JSON.parse(fs.readFileSync(r.file, 'utf8')), { a: 1 });
});

test('the oracle line parses as FM-01.oracle parses it, and a second line for the same name is refused', () => {
  const d = tmp(), f = path.join(d, 'l2-sets.json'), list = path.join(d, 'oracle.sha256');
  fs.writeFileSync(f, '[1]'); fs.writeFileSync(list, 'aa  main.json\n');
  const [h, n] = oracleLine(f).split(/\s+\*?/);
  assert.deepEqual([h, n], [hash(f), 'l2-sets.json']);
  assert.equal(addOracleLine(f, list), true);
  assert.equal(addOracleLine(f, list), false);
  assert.deepEqual(fs.readFileSync(list, 'utf8').split('\n').filter(Boolean), ['aa  main.json', hash(f) + '  l2-sets.json']);
});

test('the element lists record holds the 88 sets and configurations of layouts.mjs and pins the files it came from', () => {
  const out = (flag) => { const r = spawnSync(process.execPath, [path.join(HERE, 'layouts.mjs'), flag], { encoding: 'utf8', timeout: 140e3, maxBuffer: 256 * 1024 * 1024 }); return JSON.parse(r.stdout.split('\n').find((l) => l.startsWith('[') || l.startsWith('{'))); };
  const r = setsRecord();
  assert.deepEqual(r.sets, out('--sets'));
  assert.deepEqual(r.configs, out('--configs').configs);
  assert.equal(r.sets.length, 88);
  assert.equal(r.sha256.draw, hash(path.join(TOOL, 'src', 'draw.js')));
  assert.equal(r.sha256.data, hash(path.resolve(TOOL, '..', '..', 'round8', 'clickable', 'shared', 'data.js')));
  assert.ok(!Number.isNaN(Date.parse(r.made)));
  // fp-B2: the first-page oracle the view-0 sets come from is pinned, and facts.json is the line checks/oracle.sha256 holds
  assert.equal(r.sha256.facts, hash('C:/rust-work/oracle/first-page-20261201T1802Z/facts.json'));
  assert.equal(r.sha256.firstPageData, hash('C:/rust-work/oracle/first-page-20261201T1802Z/data.json'));
  assert.ok(fs.readFileSync(path.join(HERE, 'oracle.sha256'), 'utf8').includes(r.sha256.facts + '  first-page-20261201T1802Z/facts.json'));
  assert.equal(r.configs.filter((c) => c.data === 'first-page-20261201T1802Z' && c.level === 0).length, 16);
  assert.equal(r.configs.filter((c) => !c.data && c.level === 0).length, 0);
});

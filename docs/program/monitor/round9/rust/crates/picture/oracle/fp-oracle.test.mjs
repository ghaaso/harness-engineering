// fp-B3's check of its oracle files (FM-01, FM-02): the first-page cases rest on the frozen first-page oracle and say what
// its facts say; none of the round8 cases is gone. `node fp-oracle.test.mjs`.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url)), EXP = path.join(here, 'expected');
const ROUND9 = path.resolve(here, '..', '..', '..', '..');
const LOGIC = path.resolve(here, '..', 'src', 'logic', 'oracle');
const FPD = await import(pathToFileURL(path.join(ROUND9, 'migration', 'checks', 'first-page-data.mjs')).href);
const read = (f) => JSON.parse(fs.readFileSync(f, 'utf8'));
const short = (id) => String(id).slice(0, 8);
const page = FPD.pageData(FPD.readFacts(FPD.ORACLE_DIR, { verify: true }));
const by = new Map(page.sessions.map((s) => [short(s.id), s]));

test('fp-input.json carries the oracle\'s starter and status for every session it draws', () => {
  const inp = read(path.join(EXP, 'fp-input.json'));
  assert.equal(inp.asOf, page.asOf);
  assert.ok(inp.facts.length > 0);
  for (const f of inp.facts) {
    const o = by.get(short(f.id)); assert.ok(o, f.id + ' is not in the oracle');
    for (const k of ['starter', 'status', 'tookOverFrom']) assert.equal(FPD.keyOf(f[k]), FPD.keyOf(o[k]), f.id + ' ' + k);
    const d = inp.day.sessions.find((s) => s.id === f.id);
    if (o.starter.value.kind === 'you') assert.equal(d.parent, null, f.id + ': started by him, drawn with a parent');
    else assert.equal(short(d.parent), o.starter.value.id, f.id + ': parent is not its recorded starter');
  }
});

test('every first-page group file has layouts on fp-input.json, and the round8 group files keep theirs', () => {
  for (const g of ['tree', 'cards', 'lines', 'whole', 'group']) {
    const fp = read(path.join(EXP, 'fp-' + g + '.json')), old = read(path.join(EXP, g + '.json'));
    assert.equal(fp.input, 'fp-input.json'); assert.ok(fp.layouts.length > 0, 'fp-' + g + ' is empty');
    assert.ok(old.layouts.length > 0, g + '.json lost its layouts');
  }
  assert.equal(read(path.join(EXP, 'input.json')).layouts.length, 88);
});

test('clock.json keeps its runs and acts, and its status at the oracle\'s minute is the oracle\'s', () => {
  const c = read(path.join(LOGIC, 'clock.json'));
  assert.ok(c.runs.length > 0 && c.acts.length > 0);
  const nowAt = c.status.at.find((a) => a.t === c.status.now); assert.ok(nowAt);
  assert.equal(nowAt.notJudged.length, 0);
  for (const s of nowAt.sessions) if (!s.absent) assert.equal(FPD.keyOf(s.status), FPD.keyOf(by.get(s.id).status), s.id);
  for (const a of c.status.at) if (a.t < c.status.now) for (const s of a.sessions) if (!s.absent) {
    assert.equal(s.status.how, 'not known', s.id + ' at ' + a.t + ': a past status the records cannot give');
    assert.equal(s.status.why.kind, 'no_record_by_then');
  }
});

test('the generators still make the same status cases (FM-01: from JavaScript on the frozen oracle)', () => {
  const require = createRequire(import.meta.url);
  const { statusCases } = require(path.join(LOGIC, 'fp-status.cjs'));
  assert.deepEqual(statusCases(), read(path.join(LOGIC, 'clock.json')).status);
});

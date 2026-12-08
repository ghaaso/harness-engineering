// Tests of C-053's decision (rest-read.mjs; owner: r58-1010):
//   node --test docs/program/monitor/round9/migration/checks/rest-read.test.mjs
// The samples are the record's: the installed build of 7 December at rest (DECISION.md: 52.4 % of one core, 0 bytes added)
// and while sessions wrote (the telemetry of 23:19 UTC: 176.0 CPU-s in 232.9 s, 472,988 bytes appended, the store read
// again about every 30 s); a near-zero sample passes.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { judgeRest, judgeSteady, judgeRestRead, logBytes, sideBytes, lineToAppend, REST_MS, REST_SHARE, CHECK_BYTES } from './rest-read.mjs';

test('the 7 December idle figure fails: 52.4 % of one core with 0 bytes appended', () => {
  const r = judgeRest({ cpuMs: 0.524 * 30e3, wallMs: 30e3, appended: 0 });
  assert.equal(r.pass, false); assert.match(r.text, /52\.4 % of one core/);
});
test('a near-zero sample passes', () => {
  const r = judgeRest({ cpuMs: 47, wallMs: 30.2e3, appended: 0 });
  assert.equal(r.pass, true); assert.match(r.text, /0\.2 % of one core/);
});
test('the floor is under 3 % of one core: 3 % itself fails, just under passes', () => {
  assert.equal(REST_SHARE, 0.03);
  assert.equal(judgeRest({ cpuMs: 900, wallMs: 30e3, appended: 0 }).pass, false);
  assert.equal(judgeRest({ cpuMs: 899, wallMs: 30e3, appended: 0 }).pass, true);
});
test('a window with bytes appended is not judged at rest (the telemetry of 23:19 UTC)', () => {
  const r = judgeRest({ cpuMs: 176.0e3, wallMs: 232.9e3, appended: 472988 });
  assert.equal(r.pass, false); assert.match(r.text, /not judged, 472,988 bytes/);
  assert.equal(judgeRest({ cpuMs: 10, wallMs: 30e3, appended: 1 }).pass, false);
});
test('a window shorter than 30 s, or a missing sample, fails', () => {
  assert.equal(judgeRest({ cpuMs: 10, wallMs: REST_MS - 1, appended: 0 }).pass, false);
  assert.equal(judgeRest({ cpuMs: NaN, wallMs: 30e3, appended: 0 }).pass, false);
  assert.equal(judgeRest(null).pass, false);
});

const side = 290000;
test('a steady read that re-reads the whole store fails', () => {
  const s = judgeSteady({ appended: 1500, files: 1, side, readBytes: 1365823534, takenMs: 9400 });
  assert.equal(s.pass, false); assert.equal(s.allowed, 1500 + CHECK_BYTES + side);
});
test('a steady read of the line, its checks and the side files passes', () => {
  assert.equal(judgeSteady({ appended: 1500, files: 1, side, readBytes: 1500 + CHECK_BYTES, takenMs: 120 }).pass, true);
  assert.equal(judgeSteady({ appended: 1500, files: 1, side, readBytes: 1500 + CHECK_BYTES + side, takenMs: 120 }).pass, true);
  assert.equal(judgeSteady({ appended: 1500, files: 1, side, readBytes: 1500 + CHECK_BYTES + side + 1, takenMs: 120 }).pass, false);
});
test('a line never taken in, or bytes read not known, fails', () => {
  assert.match(judgeSteady({ appended: 1500, files: 1, side, readBytes: 0, takenMs: null }).text, /not taken in/);
  assert.equal(judgeSteady({ appended: 1500, files: 1, side, readBytes: 0, takenMs: null }).pass, false);
  assert.equal(judgeSteady({ appended: 1500, files: 1, side, readBytes: NaN, takenMs: 100 }).pass, false);
});
test('the check passes only when both parts pass', () => {
  const rest = { cpuMs: 47, wallMs: 30e3, appended: 0 }, good = { appended: 1500, files: 1, side, readBytes: 1600, takenMs: 100 };
  assert.equal(judgeRestRead({ rest, steady: good }).pass, true);
  assert.equal(judgeRestRead({ rest: { ...rest, cpuMs: 15720 }, steady: good }).pass, false);
  assert.equal(judgeRestRead({ rest, steady: { ...good, readBytes: 1365823534 } }).pass, false);
  assert.match(judgeRestRead({ rest, steady: good }).value, /^at rest .*; steady read /);
});

// tr-U14 (r58-1014): what tr-U12's 788,267 bytes for an 847-byte line are made of, on the main fixture (873 side files,
// 287,228 bytes; floor 292,235). Each read and its bytes, summed to the byte:
//   the session cache's read of the file appended to (cache.rs read_since: 4,096 + 64 checked, the 847 added)     5,007
//   the asks read of the same file (cache.rs ask_since, tr-U5: the same checks and the 847 again)                    5,007
//   871 helpers' meta files read whole (snapshot.rs list_session)                                                  269,287
//   .claude/settings.json of each session's own working folder (snapshot.rs hooks_in_settings), once per session:
//   63 reads of 3 files outside the copy: 61 x 8,280 + 3,394 + 492                                                 508,966
// The design's own reads, each bounded: the two reads of the line (the line + 4,160 each), the meta files (their bytes,
// counted before the start) and each distinct settings file once (12,166): 291,467, under the floor, so the floor does not
// move. The other 60 reads of the same 8,280-byte file (496,800 bytes) are not called for by the design: the check keeps
// failing, and CHECKS.md names that read as accepted by the owner (r58-1014).
const FX = { appended: 847, files: 1, side: 287228, takenMs: 200 };
test('the floor stays 292,235 on the main fixture; tr-U12\'s 788,267 bytes still fail it', () => {
  const s = judgeSteady({ ...FX, readBytes: 788267 });
  assert.equal(s.allowed, 292235); assert.equal(s.pass, false);
  assert.equal(5007 + 5007 + 269287 + 508966, 788267);
});
test('the design\'s own reads (291,467) pass the floor unchanged; the 60 repeated settings reads are what fails', () => {
  const own = 2 * (847 + CHECK_BYTES) + 269287 + (8280 + 3394 + 492);
  assert.equal(own, 291467);
  assert.equal(judgeSteady({ ...FX, readBytes: own }).pass, true);
  assert.equal(judgeSteady({ ...FX, readBytes: own + 60 * 8280 }).pass, false);
});
test('a whole-file re-read (tr-U11: 71,040,654 bytes) and the installed program (1,439,681,380 bytes) fail', () => {
  assert.equal(judgeSteady({ ...FX, readBytes: 71040654 }).pass, false);
  assert.equal(judgeSteady({ ...FX, readBytes: 1439681380 }).pass, false);
});

test('logBytes sums transcripts and hook logs only; sideBytes the other files; the line copies the newest transcript', () => {
  const fx = fs.mkdtempSync(path.join(os.tmpdir(), 'rest-read-test-')), proj = path.join(fx, 'home', '.claude', 'projects', 'p'), logs = path.join(fx, 'repo', '.claude', 'logs');
  fs.mkdirSync(path.join(proj, 's1', 'subagents'), { recursive: true }); fs.mkdirSync(logs, { recursive: true });
  fs.writeFileSync(path.join(proj, 'old.jsonl'), '{"uuid":"u-old","type":"user"}\n');
  fs.writeFileSync(path.join(proj, 's1', 'subagents', 'agent-a.jsonl'), '{"x":1}\n');
  fs.writeFileSync(path.join(proj, 's1', 'subagents', 'agent-a.meta.json'), '{"a":1}');
  fs.writeFileSync(path.join(logs, 'tier.jsonl'), '{"t":1}\n');
  fs.writeFileSync(path.join(fx, 'repo', '.claude', 'settings.json'), '{}');
  const later = Date.now() + 5000; fs.writeFileSync(path.join(proj, 'new.jsonl'), '{"uuid":"u1","type":"user"}\n{"uuid":"u2","type":"assistant"}\n{"half');
  fs.utimesSync(path.join(proj, 'new.jsonl'), later / 1000, later / 1000);
  assert.equal(logBytes(fx), ['old.jsonl', 'new.jsonl', 's1/subagents/agent-a.jsonl'].reduce((n, x) => n + fs.statSync(path.join(proj, x)).size, 0) + 8);
  assert.equal(sideBytes(fx), 7 + 2);
  const l = lineToAppend(fx, Date.UTC(2026, 11, 8)), o = JSON.parse(l.text);
  assert.equal(path.basename(l.file), 'new.jsonl'); assert.ok(l.text.endsWith('}\n'));
  assert.equal(o.parentUuid, 'u2'); assert.notEqual(o.uuid, 'u2'); assert.equal(o.type, 'assistant'); assert.equal(o.timestamp, '2026-12-08T00:00:00.000Z');
  fs.rmSync(fx, { recursive: true, force: true });
});

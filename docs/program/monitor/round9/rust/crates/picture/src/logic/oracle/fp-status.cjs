// The status cases of the clock oracle (fp-B3; FIRST-PAGE-ORCH.md (b) 3 and (a) point 9; SRS R-028 as changed, R-090,
// R-092; FM-01). `node fp-status.cjs` adds the key `status` to clock.json beside its runs and acts, which it leaves as they
// are (it checks that). The facts are the first-page oracle's (C:/rust-work/oracle/first-page-20261201T1802Z, facts.json
// checked against checks/oracle.sha256), in the page's data shape of checks/first-page-data.mjs (fp-B1): each status a Known
// of crates/truth. The session starts are those of the oracle's data.json with second files joined (R-091), as
// crates/picture/oracle/fp-common.mjs joins them.
//
// The cases: at each time t, each session's status as History shows it at t.
// - t at the oracle's minute: the oracle's Known status, as it is.
// - t before a session's start: the session is not on the page (`absent`).
// - t earlier than the oracle's minute, a status recorded from the app's record (archived): the app's record holds only its
//   latest state, so at t it is not known, why `no_record_by_then` at t (R-028 as changed; FIRST-PAGE-ORCH.md (a) point 9).
// - t earlier, a status worked out from the session's own records: the oracle's scripts (first-page-poc build.mjs) work a
//   status out at their own minute only, so no JavaScript gives it at t; such a session is listed in `notJudged` at t, not
//   given a made-up word. A test must not expect anything of it there.
// - A session of the oracle with no file in data.json (one that is not of the day) is not on the page; it is listed in
//   `notInData`, with no case.
'use strict';
const fs = require('fs');
const path = require('path');
const crypto = require('crypto');

const ROUND9 = path.resolve(__dirname, '..', '..', '..', '..', '..', '..');
const FPD = require(path.join(ROUND9, 'migration', 'checks', 'first-page-data.mjs'));
const short = (id) => String(id).slice(0, 8);

function starts() {
  const raw = fs.readFileSync(path.join(FPD.ORACLE_DIR, 'data.json')), run = JSON.parse(fs.readFileSync(path.join(FPD.ORACLE_DIR, 'run.json'), 'utf8'));
  const rec = (run.files || []).find((f) => f.path === 'data.json');
  if (!rec || rec.sha256 !== crypto.createHash('sha256').update(raw).digest('hex')) throw new Error('data.json of the first-page oracle is not the one its run.json names');
  return JSON.parse(raw.toString('utf8'));
}

function statusCases() {
  const facts = FPD.readFacts(FPD.ORACLE_DIR, { verify: true }), page = FPD.pageData(facts), D = starts();
  const now = Math.round((page.asOfMs - D.baseMs) / 6000) / 10, startOf = new Map();
  facts.sessions.forEach((s) => { const ms = D.sessions.filter((x) => (s.files || [s.id]).some((f) => short(f) === short(x.id))).map((x) => x.start); if (ms.length) startOf.set(short(s.id), Math.min(...ms)); });
  const first = Math.min(...startOf.values()), day0 = Math.floor(now / 1440) * 1440;
  const times = [...new Set([first + 1, Math.max(first + 1, day0 + 9 * 60), now - 180, now - 30, now].map((t) => Math.round(t * 10) / 10))].sort((a, b) => a - b);
  const at = times.map((t) => {
    const sessions = [], notJudged = [];
    for (const s of page.sessions) {
      const st = startOf.get(short(s.id));
      if (st === undefined) continue;
      if (st > t) { sessions.push({ id: short(s.id), absent: true }); continue; }
      if (Math.abs(t - now) < 1e-6) { sessions.push({ id: short(s.id), status: s.status }); continue; }
      if (s.status.how === 'recorded' && s.expectPlace.status === 'app_record') { sessions.push({ id: short(s.id), status: { how: 'not known', why: { kind: 'no_record_by_then', at_ms: D.baseMs + t * 60000 } } }); continue; }
      notJudged.push(short(s.id));
    }
    return { t, at_ms: D.baseMs + t * 60000, sessions, notJudged };
  });
  const notInData = page.sessions.filter((s) => !startOf.has(short(s.id))).map((s) => short(s.id));
  return { oracle: FPD.ORACLE_DIR, asOf: page.asOf, now, base_ms: D.baseMs, times, notInData, at };
}

if (require.main === module) {
  const f = path.join(__dirname, 'clock.json'), before = JSON.parse(fs.readFileSync(f, 'utf8'));
  const status = statusCases(), next = Object.assign({}, before, { status });
  for (const k of Object.keys(before)) if (k !== 'status' && JSON.stringify(before[k]) !== JSON.stringify(next[k])) throw new Error('clock.json ' + k + ' would change');
  fs.writeFileSync(f, JSON.stringify(next) + '\n');
  const n = status.at.reduce((a, x) => a + x.sessions.filter((s) => !s.absent).length, 0), nj = status.at.reduce((a, x) => a + x.notJudged.length, 0);
  console.log('clock.json status:', status.times.length, 'times,', n, 'status cases,', nj, 'not judged');
}
module.exports = { statusCases };

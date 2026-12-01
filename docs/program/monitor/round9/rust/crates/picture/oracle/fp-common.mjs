// The first-page cases of the layout oracle (fp-B3; FIRST-PAGE-ORCH.md (b) 3; PLAN.md step 7.4; SRS R-001, R-031 as changed,
// R-090, R-091, R-092; FM-01, FM-02). Same JavaScript as common.mjs: today's tool/src/draw.js `layoutPicture`, fed the day
// by today's page code (tool/index.html `TOOL_INDEX`, app.js's `dayName`). What changes is the data: the day is the
// first-page oracle's own data.json (C:/rust-work/oracle/first-page-20261201T1802Z, made from the fixture
// 20261201T1802Z-fp; its sha256 is checked against run.json), and each session's starter and status are the oracle's facts
// in the page's data shape (checks/first-page-data.mjs of fp-B1, facts.json checked against checks/oracle.sha256).
//
// How the facts enter today's data shape, and what that cannot carry (his point 10: nothing is made up):
// - Second files (R-091): a session file the oracle names as the second file of a session is joined into that session
//   (segments, waits, steps, helpers, owner messages, tokens and events), as one session. Files the oracle does not hold
//   are left out and listed in `unheld`.
// - Starter (R-031): `parent` is the starting session's id when the oracle records one; null when he started it. A starter
//   the oracle does not know is refused (there are none in this oracle). A starter that is not on show stays named in
//   `parent` and is listed in `notOnShow`: today's draw.js draws such a session as a root, which the approved picture does
//   not, so a test must not take that session's line from these files.
// - Status (R-092), at the oracle's minute only (its facts are as of then): draw.js knows four words. working, quiet: the
//   same word; waits for you: waiting, with the session's last wait record at or before then (none is made up: a session
//   without one keeps today's word and is listed in `noWaitRecord`); finished and abandoned: ended. The true word, with how
//   it is known, is in fp-input.json `facts` (the Known of crates/truth), so a test reads the status from there; what these
//   files fix is the layout draw.js makes of it.
// - Not remade here, because no JavaScript makes them: the layers of R-001 (one box per session he started, opened one
//   level at a time), the wrapped rows of R-009 and the Hooks block. The l2 sets (fp-B2) and the page checks (fp-B4) judge
//   those.
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import crypto from 'node:crypto';
import { createRequire } from 'node:module';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { approx, links, inn, normal } from './common.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const ROUND9 = path.resolve(here, '..', '..', '..', '..');
const TOOL = path.join(ROUND9, 'tool');
const require = createRequire(import.meta.url);
const { layoutPicture } = require(path.join(TOOL, 'src', 'draw.js'));
const FPD = await import(pathToFileURL(path.join(ROUND9, 'migration', 'checks', 'first-page-data.mjs')).href);
export const ORACLE_DIR = FPD.ORACLE_DIR;
export { approx, links, inn, normal, layoutPicture };
const short = (id) => String(id).slice(0, 8);
const WORD = { working: 'working', quiet: 'quiet', 'waits for you': 'waiting', finished: 'ended', abandoned: 'ended' };

function dataJson() {
  const raw = fs.readFileSync(path.join(ORACLE_DIR, 'data.json'));
  const run = JSON.parse(fs.readFileSync(path.join(ORACLE_DIR, 'run.json'), 'utf8'));
  const rec = (run.files || []).find((f) => f.path === 'data.json'), h = crypto.createHash('sha256').update(raw).digest('hex');
  if (!rec || rec.sha256 !== h) throw new Error('data.json of the first-page oracle is not the one its run.json names');
  return JSON.parse(raw.toString('utf8'));
}

// today's page code builds the day's indexes and stateAt (tool/index.html, the TOOL_INDEX function), and app.js its dayName
function index(D) {
  const html = fs.readFileSync(path.join(TOOL, 'index.html'), 'utf8');
  const a = html.indexOf('window.TOOL_INDEX = function (D) {'), b = html.indexOf('window.TOOL_INDEX(window.TOOL_DATA);');
  if (a < 0 || b < a) throw new Error('tool/index.html: TOOL_INDEX has another shape than expected');
  const sb = { window: {}, Math, JSON }; vm.createContext(sb); vm.runInContext(html.slice(a, b), sb, { filename: 'index.html' }); sb.window.TOOL_INDEX(D);
  const BASE = new Date(2026, 10, 18).getTime(), DN = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
  const MN = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
  D.dayName = function (t) { const d = new Date(BASE + Math.floor(t / 1440) * 86400000 + 43200000); return DN[d.getDay()] + ' ' + d.getDate() + ' ' + MN[d.getMonth()]; };
  return D;
}

const byStart = (x, y) => (Array.isArray(x) ? x[0] - y[0] : x.start - y.start);

// the day with the oracle's facts in it
export function fpDay() {
  const facts = FPD.readFacts(ORACLE_DIR, { verify: true }), page = FPD.pageData(facts), D = dataJson();
  const pageBy = new Map(page.sessions.map((s) => [short(s.id), s]));
  const firstOf = new Map(); facts.sessions.forEach((s) => (s.files || [s.id]).forEach((f) => firstOf.set(short(f), short(s.id))));
  const joined = [], unheld = [];
  for (const s of D.sessions) {
    const first = firstOf.get(short(s.id));
    if (!first) { unheld.push(s.id); continue; }
    if (first === short(s.id)) continue;
    const into = D.sessions.find((x) => short(x.id) === first);
    if (!into) throw new Error('second file ' + s.id + ' of ' + first + ', which data.json lacks');
    for (const k of ['segs', 'waits', 'steps', 'owner', 'tokens', 'helpers']) into[k] = (into[k] || []).concat(s[k] || []).sort(k === 'owner' ? (x, y) => x - y : byStart);
    into.start = Math.min(into.start, s.start); into.end = into.end === null || s.end === null ? null : Math.max(into.end, s.end);
    joined.push([s.id, into.id]);
  }
  const rename = new Map(joined), drop = new Set(unheld);
  D.sessions = D.sessions.filter((s) => !rename.has(s.id) && !drop.has(s.id));
  D.events.forEach((e) => { if (rename.has(e.session)) e.session = rename.get(e.session); });
  D.events = D.events.filter((e) => !drop.has(e.session)).sort((a, b) => a.t - b.t);
  const shown = new Set(D.sessions.map((s) => short(s.id))), notOnShow = [];
  for (const s of D.sessions) {
    const k = pageBy.get(short(s.id));
    if (!k) throw new Error('session ' + s.id + ' is in data.json but not in the oracle');
    if (k.starter.how === 'not known') throw new Error('session ' + s.id + ': the oracle does not know its starter; today\'s data shape has no word for that');
    const v = k.starter.value;
    s.parent = v.kind === 'you' ? null : (D.sessions.find((x) => short(x.id) === v.id) || { id: v.id }).id;
    if (v.kind === 'session' && !shown.has(v.id)) notOnShow.push(s.id);
  }
  index(D);
  const now = Math.round((page.asOfMs - D.baseMs) / 6000) / 10, raw = D.stateAt, noWaitRecord = new Set();
  D.stateAt = function (m) {
    const st = raw(m);
    if (Math.abs(m - now) > 1e-6) return st;
    st.counts = { working: 0, waiting: 0, quiet: 0, ended: 0, helpers: st.counts.helpers };
    st.sessions.forEach((x) => {
      const k = pageBy.get(short(x.id)).status, w = k.how === 'not known' ? null : WORD[k.value];
      if (!w) throw new Error('session ' + x.id + ': status ' + JSON.stringify(k) + ' has no word in today\'s data shape');
      if (w === 'waiting' && !x.wait) {
        const ws = D.sessionById[x.id].waits.filter((q) => q[0] <= m);
        if (ws.length) { const q = ws[ws.length - 1]; x.wait = { from: q[0], report: q[2], question: null }; x.since = q[0]; x.state = w; } else noWaitRecord.add(x.id);
      } else x.state = w;
      if (x.state !== 'waiting') { x.wait = null; x.since = x.state === 'ended' ? D.sessionById[x.id].end : null; }
      st.counts[x.state]++;
    });
    return st;
  };
  return { D, facts, page, now, joined, unheld, notOnShow, noWaitRecord: () => [...noWaitRecord] };
}

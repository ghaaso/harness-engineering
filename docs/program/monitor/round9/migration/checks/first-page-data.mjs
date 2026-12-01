// The first-page oracle's facts in the page's data shape (fp-B1; FIRST-PAGE-ORCH.md (b) 4; PLAN.md step 7.2; SRS R-031 as
// changed, R-027, R-091, R-092; FM-01). facts.json (first-page-oracle.mjs: the approved picture's own scripts run on the
// fixture 20261201T1802Z-fp) says for each session who started it, whom it took over from and its status word, each with how
// that is known. Here each becomes the `Known` that crates/truth sends over JSON and crates/picture's SessionState reads
// (`starter: Known<Starter>`, `status: Known<Status>`): {"how": "recorded" | "worked out" | "not known", "value"?, "place" |
// "rule" | "why"}. FM-01's rule: the expected values come from JavaScript run on real files, never from the new code.
//
// What the oracle does not hold is not made up (his point 10). facts.json names a record in words ("launch record in its own
// file, and the app's record of the session agrees"), not by file and line. So a recorded fact's place here is the oracle's
// own read: {"kind": "read", "source": "first-page oracle: <its words>", "at_ms": <the fixture's now>}, a true Place, and the
// kind of place the words name (both, session_line, app_record) is kept beside it as `expectPlace`, for judging the reader's
// own place by kind (compare(..., { places: true })). A rule, word or "how" the truth crate has no name for is refused, never
// mapped to the nearest one.
//
//   node first-page-data.mjs [--oracle <dir>] [--out <file>]   writes { asOf, asOfMs, sessions: [...] } (stdout if no --out)
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { HERE, sha } from './lib.mjs';

export const ORACLE_NAME = 'first-page-20261201T1802Z';
export const ORACLE_DIR = 'C:/rust-work/oracle/' + ORACLE_NAME;
// crates/truth: the JSON words of Rule and Status (truth/src/lib.rs, `every_rule_name_is_its_json_word`).
export const RULES = ['names the session it follows', 'says it is the successor of a job one earlier session of the same starter had',
  'in a turn', 'asked you', 'work under it', 'handed over', 'said done', 'its starter is done', 'just stopped', 'left unfinished',
  'counted from the facts under it'];
export const STATUS = ['working', 'waits for you', 'quiet', 'finished', 'abandoned'];

const short = (id) => String(id).slice(0, 8);
const refuse = (id, what) => { throw new Error('session ' + id + ': ' + what + ' (facts.json changed, or the truth crate lacks a name for it)'); };

/** facts.json of the oracle folder; with verify, its sha256 must be the line checks/oracle.sha256 holds for it. */
export function readFacts(dir = ORACLE_DIR, { verify = false } = {}) {
  const raw = fs.readFileSync(path.join(dir, 'facts.json'));
  if (verify) {
    const line = fs.readFileSync(path.join(HERE, 'oracle.sha256'), 'utf8').split('\n').map((l) => l.split(/\s+\*?/)).find(([, n]) => n === ORACLE_NAME + '/facts.json');
    if (!line) throw new Error('checks/oracle.sha256 has no line for ' + ORACLE_NAME + '/facts.json');
    if (line[0] !== sha(raw)) throw new Error(path.join(dir, 'facts.json') + ' is not the frozen oracle (sha256 differs from checks/oracle.sha256)');
  }
  return JSON.parse(raw.toString('utf8'));
}

const placeOf = (record, atMs) => ({ kind: 'read', source: 'first-page oracle: ' + record, at_ms: atMs });

/** The kind of Place the oracle's words name for a recorded fact; null for a fact that is not recorded. */
export function placeNamed(kind, f) {
  if (f.how !== 'recorded') return null;
  const r = String(f.record || '');
  if (kind === 'starter') {
    if (f.kind === 'session' && /launch record in its own file/.test(r)) return /app's record of the session agrees/.test(r) ? 'both' : 'session_line';
    if (f.kind === 'you' && /first message is marked as typed by you/.test(r)) return 'session_line';
  }
  if (kind === 'status' && f.rule === 'archived' && /archived in the app/.test(r)) return 'app_record';
  return refuse(f.id || '?', 'a recorded ' + kind + ' whose record names no known place: "' + r + '"');
}

/** facts.json's starter as Known<Starter>. */
export function starterKnown(f, atMs, id = '?') {
  if (!f) return refuse(id, 'no starter');
  if (f.how === 'not known') return { how: 'not known', why: { kind: 'no_starter_record' } };
  const value = f.kind === 'you' ? { kind: 'you' } : f.kind === 'session' && f.by ? { kind: 'session', id: short(f.by) } : refuse(id, 'starter kind ' + f.kind);
  if (f.how === 'recorded') return { how: 'recorded', value, place: placeOf(f.record, atMs) };
  if (f.how === 'worked out' && RULES.includes(f.rule)) return { how: 'worked out', value, rule: f.rule };
  return refuse(id, 'starter how ' + f.how + ' rule ' + f.rule);
}

/** facts.json's status as Known<Status>. */
export function statusKnown(f, atMs, id = '?') {
  if (!f) return refuse(id, 'no status');
  if (f.how === 'not known') return { how: 'not known', why: { kind: 'no_record' } };
  if (!STATUS.includes(f.word)) return refuse(id, 'status word ' + f.word);
  if (f.how === 'recorded') return { how: 'recorded', value: f.word, place: placeOf(f.record, atMs) };
  if (f.how === 'worked out' && RULES.includes(f.rule)) return { how: 'worked out', value: f.word, rule: f.rule };
  return refuse(id, 'status how ' + f.how + ' rule ' + f.rule);
}

/** facts.json's take-over as Known<String> (the short id it took over from), or null where it took over from none. */
export function takeOverKnown(f, atMs, id = '?') {
  if (f === null || f === undefined) return null;
  if (f.how === 'worked out' && RULES.includes(f.rule) && f.from) return { how: 'worked out', value: short(f.from), rule: f.rule };
  return refuse(id, 'take-over how ' + f.how + ' rule ' + f.rule);
}

/** The page data: one row per session of facts.json, in its order, to set on SessionState by id. */
export function pageData(facts) {
  const atMs = Date.parse(facts.asOf); if (!Number.isFinite(atMs)) throw new Error('facts.json has no asOf');
  const seen = new Set();
  const sessions = (facts.sessions || []).map((s) => {
    if (!s.id || seen.has(s.id)) refuse(s.id, 'no id, or the id twice'); seen.add(s.id);
    return { id: s.id, today: s.today === true, starter: starterKnown(s.starter, atMs, s.id), status: statusKnown(s.status, atMs, s.id),
      tookOverFrom: takeOverKnown(s.tookOverFrom, atMs, s.id),
      expectPlace: { starter: placeNamed('starter', { ...s.starter, id: s.id }), status: placeNamed('status', { ...s.status, id: s.id }) } };
  });
  return { asOf: facts.asOf, asOfMs: atMs, sessions };
}

/** What a Known says, without where: how, the value's name and the rule. Absent and null read as "absent", never a value. */
export function keyOf(k) {
  if (k === undefined || k === null) return 'absent';
  if (k.how === 'not known') return 'not known';
  const v = k.value, name = v && typeof v === 'object' ? (v.kind === 'session' ? 'session ' + short(v.id) : String(v.kind)) : String(v);
  return k.how + ' | ' + name + (k.how === 'worked out' ? ' | ' + k.rule : '');
}
const placeKind = (k) => (k && k.how === 'recorded' && k.place ? k.place.kind : null);

/**
 * The oracle's page data against other sessions (the reader's output, or a page's state), by id. A difference is
 * { id, field, want, got }: a session the oracle has and the other lacks, or a starter, status or take-over that says another
 * thing. With places, a recorded fact must also rest on the kind of place the oracle's words name. Sessions the oracle
 * does not have are listed in extra, not judged.
 */
export function compare(oracle, other, { places = false } = {}) {
  const by = new Map((other || []).map((s) => [short(s.id), s])), diffs = [];
  for (const o of oracle.sessions) {
    const s = by.get(short(o.id));
    if (!s) { diffs.push({ id: o.id, field: 'session', want: 'present', got: 'absent' }); continue; }
    for (const field of ['starter', 'status', 'tookOverFrom']) {
      const want = keyOf(o[field]), got = keyOf(s[field] === undefined && field === 'tookOverFrom' ? null : s[field]);
      if (want !== got) diffs.push({ id: o.id, field, want, got });
      else if (places && o.expectPlace[field] && placeKind(s[field]) !== o.expectPlace[field]) diffs.push({ id: o.id, field: field + ' place', want: o.expectPlace[field], got: String(placeKind(s[field])) });
    }
  }
  const mine = new Set(oracle.sessions.map((o) => short(o.id)));
  return { diffs, extra: [...by.keys()].filter((id) => !mine.has(id)) };
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const a = process.argv.slice(2), o = {}; for (let i = 0; i < a.length; i++) if (a[i].startsWith('--')) o[a[i].slice(2)] = a[i + 1] && !a[i + 1].startsWith('--') ? a[++i] : true;
  try {
    const dir = o.oracle ? String(o.oracle) : ORACLE_DIR, d = pageData(readFacts(dir, { verify: !o.oracle }));
    const text = JSON.stringify(d, null, 1);
    if (o.out) { fs.writeFileSync(String(o.out), text); console.log('first-page data: ' + d.sessions.length + ' sessions to ' + o.out); } else process.stdout.write(text + '\n');
  } catch (e) { console.log('FAIL first-page-data found ' + (e && e.message ? e.message : e)); process.exit(1); }
}

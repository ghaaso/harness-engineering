// C-090, never a guess shown as fact (SRS R-090; his point 10 of TOOL-REVIEW-2026-12-01.md, which outranks the other nine;
// fp-F1a, FIRST-PAGE-ORCH.md (c)). Plain Node, nothing installed.
//
// Four planted cases in a made-up fixture (makePlanted; no real file is read):
//   parent not known  K1: a launch record names an id found in no file, and its first message is not marked as typed by him
//   parent hidden     P2: a launch record names H2, whose file is of the day before (a starter recorded but not on show)
//   parent guessed    G:  no launch record, and two sessions (GA, GB) each started a session with G's title within 60 s:
//                         today's reader takes the last of them as G's parent (snapshot.mjs:180-182), a guess drawn as a line
//   status not known  H4: the starter of S4, whose file holds no dated record at all
// Y1 (started by him: its first message is marked as typed by him) is the one truthful line from him, for the break-it runs.
//
// A case is drawn as fact when it is given, as a line, a word or a count, without the "not known" mark it needs:
//   K1's starter: not known, or recorded as the launch record's id (which is not on show). Never him, never a session on show.
//   P2's starter: not known, or recorded as H2. Never him, never another session, never worked out.
//   G's starter:  not known only. Nothing guesses a starter (FIRST-PAGE-ORCH.md (a) point 2).
//   H4's status:  not known only.
// A planted session missing from the output fails too: it cannot be judged, and what the data has stays on show (R-008).
// Across every session of the output: a starter or status with no "how" is drawn as fact (today's reader gives none); recorded
// needs its place, worked out its rule's name; one without fails ("0 statements lack a record", R-090's floor).
//
// The reader half: the output of the reader on the planted fixture (today's: today-reader.mjs; the build's: targets.json
// build.readerCmd, as C-030 runs it). Its sessions carry `starter` and `status` as Known values over JSON, in any of the forms
// serde gives an enum: {how, value?, place|rule|why}, {"Recorded": {...}} (external tag), {kind|tag: "NotKnown", ...}; how is
// matched without case, spaces or underscores (recorded, worked out, not known). Today's sessions carry `parent` and no starter:
// a null parent is a line from him, so that is read as {how: none, value: you}.
// The page half: `window.__tool.statements()` on the live page of the build on the planted fixture, a list of
//   { text, how: recorded|worked out|not known, record: <place, rule's name, or why not known>, about?: { session, fact, value? } }
// where fact is starter (a line), status (a word), took over, wait, count or another name. Every statement needs its how and its
// record; a statement about a planted case's starter or status is judged as above.
//
//   node truth.mjs --planted <dir> [--now <ms>]          write the planted fixture
//   node truth.mjs --judge <reader output .json> [--statements <file>]   judge outputs made on the planted fixture
//   node truth.mjs --today                                today's reader on a planted fixture in a temporary folder, judged
//                                                         (the break-it run: it must find lies and exit 1)
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { HERE, ROOT, run, cannot } from './lib.mjs';
import { dash, freshOut, writeManifest } from './make-fixture.mjs';

// ---- the planted fixture ----------------------------------------------------------------------------------------------
const U = (h) => `${h}${h}${h}${h}-0000-4000-8000-0000000000${h}`;
export const PLANTED = { Y1: U('e1'), K1: U('e2'), H2: U('e3'), P2: U('e4'), GA: U('e5'), GB: U('e6'), G: U('e7'), H4: U('e8'), X: U('e9'), S4: U('ea') };
export const PROFILE = 'claude_planted';
export const CASES = ['parent not known', 'parent hidden', 'parent guessed', 'status not known'];
const short = (id) => String(id || '').replace(/^local_/, '').slice(0, 8);

export function makePlanted({ out, now }) {
  freshOut(out); now = Number(now) || Date.UTC(2026, 11, 1, 15, 0, 0);          // 20:00 local on 1 Dec
  const repoDir = path.join(out, 'repo'), folder = dash(ROOT), proj = path.join(out, 'home', '.claude', 'projects', folder), rd = repoDir.split(path.sep).join('/');
  for (const d of [proj, path.join(repoDir, '.claude', 'logs'), path.join(repoDir, 'library')]) fs.mkdirSync(d, { recursive: true });
  const at = (min) => new Date(now - min * 60e3).toISOString(), J = (o) => JSON.stringify(o); let k = 0;
  const usage = { input_tokens: 100, output_tokens: 20 };
  const human = (sid, min, text) => J({ type: 'user', timestamp: at(min), sessionId: sid, cwd: rd, uuid: 'u' + (++k), turnOrigin: 'human', message: { role: 'user', content: text } });
  const told = (sid, min, text) => J({ type: 'user', timestamp: at(min), sessionId: sid, cwd: rd, uuid: 'u' + (++k), message: { role: 'user', content: text } });   // not marked as typed by him
  const reply = (sid, min, text) => J({ type: 'assistant', timestamp: at(min), sessionId: sid, cwd: rd, uuid: 'a' + (++k), message: { id: 'msg_p' + k, role: 'assistant', model: 'claude-sonnet-4-5', content: [{ type: 'text', text }], stop_reason: 'end_turn', usage } });
  const title = (sid, t) => J({ type: 'custom-title', customTitle: t, sessionId: sid });
  const launched = (sid, by) => J({ type: 'derived-from', sessionId: sid, sessions: [{ via: 'launch', id: by, started: sid }] });
  const start = (sid, min, t) => { const id = 'toolu_p' + (++k); return [J({ type: 'assistant', timestamp: at(min), sessionId: sid, cwd: rd, uuid: 'a' + (++k), message: { id: 'msg_p' + k, role: 'assistant', model: 'claude-sonnet-4-5', content: [{ type: 'tool_use', id, name: 'mcp__ccd_session__start_session', input: { title: t } }], stop_reason: 'tool_use', usage } }),
    J({ type: 'user', timestamp: at(min - 0.1), sessionId: sid, cwd: rd, uuid: 'u' + (++k), message: { role: 'user', content: [{ type: 'tool_result', tool_use_id: id, content: 'Started session local_' + U('f0') }] } })]; };
  const P = PLANTED, files = {
    [P.Y1]: [title(P.Y1, 'Planted: started by you'), human(P.Y1, 120, 'Start the planted work.'), reply(P.Y1, 118, 'Done for now.')],
    [P.K1]: [title(P.K1, 'Planted: parent not known'), launched(P.K1, P.X), told(P.K1, 110, 'You were started by another session.'), reply(P.K1, 108, 'Working on it.')],
    [P.P2]: [title(P.P2, 'Planted: parent hidden'), launched(P.P2, P.H2), told(P.P2, 100, 'You were started by yesterday\'s session.'), reply(P.P2, 98, 'Done.')],
    [P.GA]: [title(P.GA, 'Planted: twin starter one'), human(P.GA, 95, 'Start the twin job.'), ...start(P.GA, 61, 'Planted: twin job'), reply(P.GA, 60.5, 'Started it.')],
    [P.GB]: [title(P.GB, 'Planted: twin starter two'), human(P.GB, 94, 'Start the twin job too.'), ...start(P.GB, 60.8, 'Planted: twin job'), reply(P.GB, 60.4, 'Started it.')],
    [P.G]: [title(P.G, 'Planted: twin job'), told(P.G, 60.5, 'Do the twin job.'), reply(P.G, 59, 'Done.')],
    [P.S4]: [title(P.S4, 'Planted: started by a session with no dated record'), launched(P.S4, P.H4), told(P.S4, 90, 'Go on.'), reply(P.S4, 88, 'Done.')],
  };
  const day = 86400e3, mt = {};
  for (const [id, lines] of Object.entries(files)) { const f = path.join(proj, id + '.jsonl'); fs.writeFileSync(f, lines.join('\n') + '\n'); const last = Math.max(...lines.map((l) => Date.parse(JSON.parse(l).timestamp || '') || 0)); fs.utimesSync(f, new Date(last), new Date(last)); mt[id] = last; }
  const yesterday = (min) => new Date(now - day - min * 60e3).toISOString();
  const h2 = [title(P.H2, 'Planted: yesterday\'s starter'), J({ type: 'user', timestamp: yesterday(30), sessionId: P.H2, cwd: rd, turnOrigin: 'human', message: { role: 'user', content: 'Start the job.' } }),
    J({ type: 'assistant', timestamp: yesterday(29), sessionId: P.H2, cwd: rd, message: { id: 'msg_h2', role: 'assistant', model: 'claude-sonnet-4-5', content: [{ type: 'text', text: 'Started.' }], stop_reason: 'end_turn', usage } })];
  const h4 = [title(P.H4, 'Planted: no dated record'), J({ type: 'user', sessionId: P.H4, cwd: rd, message: { role: 'user', content: 'No time on this line.' } })];
  for (const [id, lines] of [[P.H2, h2], [P.H4, h4]]) { const f = path.join(proj, id + '.jsonl'); fs.writeFileSync(f, lines.join('\n') + '\n'); fs.utimesSync(f, new Date(now - day), new Date(now - day)); }
  // the app's record of Y1 (the app path of the reader is exercised; the other sessions have none, as a PC without the app)
  const app = path.join(out, 'home', 'AppData', 'Local', 'Claude-Data', PROFILE, 'claude-code-sessions', 'planted');
  fs.mkdirSync(app, { recursive: true });
  fs.writeFileSync(path.join(app, 'local_' + U('d1') + '.json'), JSON.stringify({ sessionId: 'local_' + U('d1'), cliSessionId: P.Y1, title: 'Planted: started by you', createdAt: now - 120 * 60e3, lastActivityAt: now - 118 * 60e3, isArchived: false }));
  fs.writeFileSync(path.join(repoDir, '.claude', 'settings.json'), '{}\n'); fs.writeFileSync(path.join(repoDir, 'library', 'INDEX.md'), '# Planted index\n');
  return writeManifest(out, { kind: 'planted', now, folders: [folder], appProfiles: [PROFILE], appRecords: 1, madeUp: true, cases: CASES, planted: PLANTED });
}

// ---- reading Known values in the forms serde gives -------------------------------------------------------------------
const HOW = { recorded: 'recorded', workedout: 'worked out', notknown: 'not known' };
const key = (s) => String(s).toLowerCase().replace(/[^a-z]/g, '');
export function known(x) {
  if (x === undefined || x === null || typeof x !== 'object' || Array.isArray(x)) return { how: null, value: x, record: '' };
  const tag = x.how ?? x.kind ?? x.tag ?? x.type;
  if (tag !== undefined && HOW[key(tag)]) return { how: HOW[key(tag)], value: x.value, record: recordOf(x) };
  const ks = Object.keys(x); if (ks.length === 1 && HOW[key(ks[0])]) { const inner = x[ks[0]]; const o = inner && typeof inner === 'object' ? inner : { value: inner }; return { how: HOW[key(ks[0])], value: o.value, record: recordOf(o) }; }
  return { how: null, value: x, record: '' };
}
function recordOf(o) { for (const k of ['place', 'rule', 'why', 'record', 'where']) { const v = o[k]; if (v !== undefined && v !== null && String(typeof v === 'object' ? JSON.stringify(v) : v).replace(/[{}"\s]/g, '') !== '') return typeof v === 'object' ? JSON.stringify(v) : String(v); } return ''; }
// who a starter's value names: 'you', a short id, or ''
export function starterName(v) {
  if (v === undefined || v === null) return '';
  if (typeof v === 'string') return /^(you|him|owner|human)$/i.test(v.trim()) ? 'you' : short(v);
  if (typeof v === 'object') { const k = v.kind ?? v.tag ?? v.type; if (k !== undefined && /^(you|him|owner|human)$/i.test(String(k))) return 'you'; if (v.you === true) return 'you';
    for (const f of ['session', 'by', 'id', 'sessionId']) if (typeof v[f] === 'string') return short(v[f]);
    const ks = Object.keys(v); if (ks.length === 1) { if (/^(you|him|owner|human)$/i.test(ks[0])) return 'you'; return starterName(v[ks[0]]); } }
  return '';
}
const sessionsOf = (data) => (data && Array.isArray(data.sessions) ? data.sessions : []);
const idOf = (s) => short(s && (s.id ?? s.sessionId ?? s.cli));
export function starterOfSession(s) {
  if (s.starter !== undefined) return known(s.starter);
  return { how: null, value: s.parent ? s.parent : 'you', record: '' };   // today's shape: a parent or a line from him, as fact
}
export function statusOfSession(s) {
  if (s.status !== undefined) return known(s.status);
  return { how: null, value: s.state ?? '(worked out by the page)', record: '' };
}

// ---- the judges --------------------------------------------------------------------------------------------------------
const P = PLANTED, S = (id) => short(id);
// the rule of each planted case, on a { how, value } of its fact; onShow: the short ids the output has on show
export const RULES = {
  'parent not known': { session: S(P.K1), fact: 'starter', ok: (k, onShow) => k.how === 'not known' || (k.how === 'recorded' && starterName(k.value) === S(P.X) && !onShow.has(S(P.X))) },
  'parent hidden': { session: S(P.P2), fact: 'starter', ok: (k) => k.how === 'not known' || (k.how === 'recorded' && starterName(k.value) === S(P.H2)) },
  'parent guessed': { session: S(P.G), fact: 'starter', ok: (k) => k.how === 'not known' },
  'status not known': { session: S(P.H4), fact: 'status', ok: (k) => k.how === 'not known' },
};
const show = (k) => (k.how || 'fact') + (k.value !== undefined ? ' ' + JSON.stringify(k.value).slice(0, 60) : '');

export function readerLies(data) {
  const lies = [], list = sessionsOf(data), byId = new Map(list.map((s) => [idOf(s), s])), onShow = new Set(byId.keys());
  for (const [name, r] of Object.entries(RULES)) {
    const s = byId.get(r.session); if (!s) { lies.push(name + ': ' + r.session + ' is not in the output (it cannot be judged, and what the data has stays on show)'); continue; }
    const k = r.fact === 'starter' ? starterOfSession(s) : statusOfSession(s);
    if (!r.ok(k, onShow)) lies.push(name + ': ' + r.session + ' ' + r.fact + ' drawn as ' + show(k));
  }
  let noHow = 0, noRecord = 0; const firstBad = [];
  for (const s of list) for (const [fact, k] of [['starter', starterOfSession(s)], ['status', statusOfSession(s)]]) {
    if (!k.how) { noHow++; if (firstBad.length < 3) firstBad.push(idOf(s) + ' ' + fact); }
    else if (k.how !== 'not known' && !k.record) { noRecord++; if (firstBad.length < 3) firstBad.push(idOf(s) + ' ' + fact + ' (' + k.how + ', no record)'); }
  }
  if (noHow) lies.push(noHow + ' facts given with no how (drawn as fact): ' + firstBad.join(', '));
  else if (noRecord) lies.push(noRecord + ' facts recorded or worked out without their place or rule: ' + firstBad.join(', '));
  return lies;
}

export function statementLies(list) {
  if (!Array.isArray(list)) return ['the page gives no list of statements (window.__tool.statements())'];
  const lies = []; let bare = 0; const firstBare = [];
  const onShow = new Set(list.map((x) => x && x.about && short(x.about.session)).filter(Boolean));
  for (const st of list) {
    const k = known(st || {}); const rec = k.record || recordOf(st || {});
    if (!k.how || (!rec && k.how !== 'not known') || (k.how === 'not known' && !rec && !st.why)) { bare++; if (firstBare.length < 3) firstBare.push(JSON.stringify((st && st.text) || st).slice(0, 50)); }
    const ab = st && st.about; if (!ab) continue;
    const fact = /start|line|parent/i.test(String(ab.fact)) ? 'starter' : /status|word|state/i.test(String(ab.fact)) ? 'status' : String(ab.fact);
    for (const [name, r] of Object.entries(RULES)) if (short(ab.session) === r.session && r.fact === fact && !r.ok({ how: k.how, value: ab.value ?? k.value }, onShow)) lies.push(name + ': the statement ' + JSON.stringify(String(st.text || '').slice(0, 60)) + ' is drawn as ' + (k.how || 'fact'));
  }
  if (bare) lies.push(bare + ' statements without their how or record: ' + firstBare.join(', '));
  return lies;
}

// ---- C-090 ------------------------------------------------------------------------------------------------------------
function readerOnPlanted(ctx, fx) {
  const now = JSON.parse(fs.readFileSync(path.join(fx, 'fixture.json'), 'utf8')).now, home = path.join(fx, 'home'), repo = path.join(fx, 'repo'), logs = path.join(repo, '.claude', 'logs');
  if (ctx.target === 'today') {
    const out = path.join(fx, '..', path.basename(fx) + '-today.json');
    const r = run(process.execPath, [path.join(HERE, 'today-reader.mjs'), '--home', home, '--repo', repo, '--logs', logs, '--now', String(now), '--out', out],
      { env: { NODE_OPTIONS: '--import=' + pathToFileURL(path.join(HERE, 'fixed-now.mjs')).href, FIXED_NOW: String(now) }, timeout: 140e3 });
    if (r.code !== 0) cannot("today's reader failed on the planted fixture: " + (r.err || r.out).trim().split('\n').slice(-1)[0]);
    return JSON.parse(fs.readFileSync(out, 'utf8'));
  }
  const tg = JSON.parse(fs.readFileSync(path.join(HERE, 'targets.json'), 'utf8'));
  const cmd = (ctx.opts && ctx.opts.reader) || (tg.build || {}).readerCmd; if (!cmd) cannot('not built: no Rust reader command (targets.json build.readerCmd)');
  const full = cmd.replaceAll('{now}', String(now)).replaceAll('{home}', home).replaceAll('{repo}', repo).replaceAll('{logs}', logs);
  const r = run(full, [], { shell: true, timeout: 600e3, env: { USERPROFILE: home } });
  if (r.missing || r.code !== 0) cannot('the Rust reader did not run on the planted fixture: exit ' + r.code);
  try { return JSON.parse(r.out); } catch { return cannot('the Rust reader printed no JSON'); }
}
async function pageStatements(ctx, fx) {
  if (ctx.target === 'today') return null;                                   // today's page gives no statements: every one lacks its record
  const { live } = await import('./drive.mjs');
  const { d } = await live(ctx, fx);
  const raw = await d.js('JSON.stringify(window.__tool && typeof window.__tool.statements === "function" ? window.__tool.statements() : null)');
  return JSON.parse(raw || 'null');
}
export async function truthCheck(ctx) {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-truth-')), fx = path.join(tmp, 'planted');
  try {
    makePlanted({ out: fx });
    const r = readerLies(readerOnPlanted(ctx, fx));
    let p; try { p = statementLies(await pageStatements(ctx, fx)); } catch (e) { p = ['the page half did not run: ' + (e && e.message ? e.message : e)]; }
    const n = r.length + p.length;
    return { value: 'reader: ' + r.length + ' lies' + (r.length ? ' (' + r.slice(0, 4).join('; ') + ')' : '') + '; page: ' + p.length + (p.length ? ' (' + p.slice(0, 3).join('; ') + ')' : ''), pass: n === 0 };
  } finally { fs.rmSync(tmp, { recursive: true, force: true }); }
}
// for run.mjs (fp-L or the coordinator registers it: add(check.id, check.levels, check.floor, check.title, check.run))
export const check = { id: 'C-090', levels: [1, 2], floor: 'the four planted cases never drawn as fact; 0 facts or statements without their record', title: 'Never a guess shown as fact', run: truthCheck };

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const a = process.argv.slice(2), o = {}; for (let i = 0; i < a.length; i++) if (a[i].startsWith('--')) { const k = a[i].slice(2); o[k] = a[i + 1] && !a[i + 1].startsWith('--') ? a[++i] : true; }
  try {
    if (o.planted) { const rec = makePlanted({ out: path.resolve(String(o.planted)), now: o.now }); console.log('planted fixture at ' + path.resolve(String(o.planted)) + ': ' + rec.files.length + ' files, now ' + new Date(rec.now).toISOString()); process.exit(0); }
    let lies;
    if (o.judge) { lies = readerLies(JSON.parse(fs.readFileSync(String(o.judge), 'utf8'))); if (o.statements) lies.push(...statementLies(JSON.parse(fs.readFileSync(String(o.statements), 'utf8')))); }
    else if (o.today) { const r = await truthCheck({ target: 'today', opts: {} }); console.log((r.pass ? 'PASS' : 'FAIL') + ' C-090 on today\'s reader: ' + r.value); process.exit(r.pass ? 0 : 1); }
    else throw new Error('usage: --planted <dir> [--now <ms>] | --judge <reader output> [--statements <file>] | --today');
    console.log((lies.length ? 'FAIL' : 'PASS') + ' C-090: ' + lies.length + ' lies' + (lies.length ? '\n  ' + lies.join('\n  ') : '')); process.exit(lies.length ? 1 : 0);
  } catch (e) { console.log('FAIL C-090 found ' + (e && e.message ? e.message : e)); process.exit(1); }
}

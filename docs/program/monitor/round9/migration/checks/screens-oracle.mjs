// The screens oracle (ts-S1, 2026-12-08; SRS R-001 as changed, R-092, R-095 to R-103; CHECKS.md 3.J; FM-01).
// owner: r58-1012 ("Yes, these" to the fourteen pictures of docs/program/session-tool-picture-2026-12-08/shots/)
//
// The picture session's facts.json (237 statements, each with how it is known and the record or rule under it, made by its own
// draw.mjs, measure.mjs and scan.mjs on the real files at the reading of 8 December 02:58:38 local) is turned into the statements
// each screen must make. FM-01's rule: expected values come from JavaScript run on real files, never from the new code.
//
// Where the picture's reading differs from what the reader reads on the same files (TOOL-SCREENS-STATE.md, "What cannot be built
// as drawn", point 9), the statement is bound loosely and the reason is written beside it in expected.json; no floor is fitted
// to the picture's number (r58-1014):
//   exact     the build's statement holds the picture's words (case, spacing and curly quotes aside) with the same mark
//   pattern   the same words with any numbers: counts from scan.mjs's head-and-tail read, token sums of the installed tool
//   at-least  refusal counts from the hook logs alone: the reader also reads the transcripts, so at least the picture's count
//   scope     "N other projects not read": the reader reads every project, so the screen states its scope instead
//   shared    two statements made before any screen was set (draw.mjs registers them outside a screen): bound to none
//
//   node screens-oracle.mjs --make-fixture <dir> --repo <checkout>   the session files as they stood at the reading (new folder)
//   node screens-oracle.mjs --freeze [<dir>] [--facts <file>]                        facts.json and expected.json into the oracle folder, and
//                                                                     their lines into checks/oracle.sha256 (never over a line)
//   node screens-oracle.mjs --expected [--facts <file>]                              the counts per screen and binding
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL, fileURLToPath } from 'node:url';
import { HERE, ROOT, RW, sha, cannot, targets } from './lib.mjs';
import { makeMain, copyAppRecords, writeManifest } from './make-fixture.mjs';
import { STATUS_WORDS } from './first-page-oracle.mjs';

export const PICTURE = path.join(ROOT, 'docs', 'program', 'session-tool-picture-2026-12-08');
export const ORACLE_NAME = 'screens-20261208';
export const ORACLE_DIR = 'C:/rust-work/oracle/' + ORACLE_NAME;
export const FIXTURE_DIR = 'C:/rust-work/fixtures/20261208-screens';
export const READING_MS = Date.parse('2026-12-07T21:58:38.452Z');      // facts.json "reading"; data.json madeMs
export const QUESTION_MS = Date.parse('2026-12-07T14:22:40.000Z');     // screen 03 "as it stood Mon 7 Dec 19:22" (draw.mjs: read 19:22:40)
export const TZ_MINUTES = 300;                                          // the times on the pictures are local at UTC+5 (draw.mjs TZ)

const S = (n, check, req, title) => ({ n, check, req, title, floor: 'every statement of picture ' + n + ' in the screens oracle, with its mark (CHECKS.md 3.J)' });
export const SCREENS = [
  S('01', 'C-101', 'R-001, R-092', 'Now'), S('02', 'C-102', 'R-001, R-064', 'One coordinator and its sessions'),
  S('03', 'C-103', 'R-001', 'A waiting question'), S('04', 'C-104', 'R-096', 'While you were away'),
  S('05', 'C-105', 'R-001, R-063', 'One session'), S('06', 'C-106', 'R-097, R-063', 'Refused calls'),
  S('07', 'C-107', 'R-098', 'Tokens'), S('08', 'C-108', 'R-099', 'Find a session'), S('09', 'C-109', 'R-100', 'Hand over'),
  S('10', 'C-110', 'R-001', 'Now at 1000 px'), S('11', 'C-111', 'R-102, R-064', 'Stopping a session'),
  S('12', 'C-112', 'R-095', 'Now, one layer'), S('13', 'C-113', 'R-095', 'Now, every layer'), S('14', 'C-114', 'R-101', 'Now with older sessions'),
];
export const NOW_SCREENS = ['01', '12', '13', '14'];

export const WHY = {
  pattern: 'a number from the picture\'s own reading (scan.mjs reads the head and tail of each file; the token sums are the installed tool\'s per-file counts): the reader reads whole files and counts once per message id, so on the same files it may give another number (TOOL-SCREENS-STATE.md, cannot be built as drawn, point 9); the words and the mark are the floor, not the number',
  'at-least': 'counted from the hook logs alone: the reader also reads refusals from the transcripts (anyone\'s hooks, r58-1011), so its count is at least the picture\'s',
  scope: 'the picture read one project; the reader reads every project (step 1, U3), so the screen states which projects it read, not this count',
  shared: 'registered by draw.mjs before any screen was set; it is not said by one screen',
};
const SCAN = /head and the tail|first records of this project|first and last records|start records of the sessions under it|their first records name/;
const TOKENS = /token counts/;
const LOGS = /(hooks?|check)[’']s? logs?\b/;
export const norm = (t) => String(t).replace(/[’‘]/g, "'").replace(/[“”]/g, '"').replace(/\s+/g, ' ').trim().replace(/\.$/, '').toLowerCase();
const NUM = /\d+(?:[.,]\d+)?/g, NUM_SRC = '\\d+(?:[.,]\\d+)?';
const reEsc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
export const patternOf = (t) => new RegExp(norm(t).split(NUM).map(reEsc).join(NUM_SRC));
const firstNum = (t) => { const m = String(t).match(NUM); return m ? Number(m[0].replace(',', '.')) : NaN; };

/** How a statement of facts.json is bound (see the header). */
export function bindOf(f) {
  const says = String(f.says), r = String(f.record || '');
  if (/other projects? (not read|wrote session files)/.test(says)) return 'scope';
  if (LOGS.test(r) && /^\d/.test(says)) return 'at-least';
  if (SCAN.test(r) || TOKENS.test(r)) return 'pattern';
  return 'exact';
}

/** facts.json -> { screens: { '01': { check, req, title, now, statements: [{ id, says, how, record, bind, why? }] } }, shared } */
export function expected(facts) {
  if (Date.parse(facts.reading) !== READING_MS) throw new Error('facts.json is of another reading (' + facts.reading + '), not the approved pictures\'');
  const meta = Object.fromEntries(SCREENS.map((s) => [s.n, s])), screens = {}, shared = [];
  for (const f of facts.facts) {
    const n = String(f.screen).slice(0, 2);
    if (!meta[n]) { shared.push({ says: f.says, how: f.how, record: f.record, bind: 'shared', why: WHY.shared }); continue; }
    const sc = screens[n] || (screens[n] = { check: meta[n].check, req: meta[n].req, title: String(f.screen).slice(3), now: n === '03' ? QUESTION_MS : READING_MS, statements: [] });
    const bind = bindOf(f);
    sc.statements.push({ id: 'S' + n + '.' + String(sc.statements.length + 1).padStart(2, '0'), says: f.says, how: f.how, record: f.record, bind, ...(WHY[bind] ? { why: WHY[bind] } : {}) });
  }
  return { kind: 'screens oracle', reading: facts.reading, readingMs: READING_MS, questionNowMs: QUESTION_MS, tzMinutes: TZ_MINUTES, fixture: FIXTURE_DIR, screens, shared };
}

// ---- judging a build's statements: [{ says, how, quote? }]
export const markOk = (want, got) => got.how === want || (want === 'the session says' && got.how === 'recorded' && got.quote === true);
export function matches(e, g) {
  const t = norm(g.says);
  if (e.bind === 'exact') return t.includes(norm(e.says));
  if (e.bind === 'scope') return /project/.test(t);
  const m = t.match(patternOf(e.says)); if (!m) return false;
  return e.bind !== 'at-least' || firstNum(m[0]) >= firstNum(norm(e.says));
}
const ORDER = { exact: 0, 'at-least': 1, pattern: 2, scope: 3 };
/** The expected statements the build does not make: [{ id, says, why }]. Each build statement answers one expected one. */
export function compare(want, got) {
  const used = new Set(), miss = [];
  for (const e of [...want].sort((a, b) => ORDER[a.bind] - ORDER[b.bind])) {
    let i = got.findIndex((g, k) => !used.has(k) && matches(e, g) && (e.bind === 'scope' || markOk(e.how, g)));
    if (i >= 0) { used.add(i); continue; }
    i = got.findIndex((g, k) => !used.has(k) && matches(e, g));
    miss.push({ id: e.id, says: e.says, why: i >= 0 ? 'said, marked ' + got[i].how + ' (wanted ' + e.how + ')' : 'not said' });
  }
  return miss.sort((a, b) => a.id.localeCompare(b.id));
}
/** R-092 as changed: the status word of a statement, or null. The pictures write "stopped, no report" three ways. */
export const WORD_OF = { working: 'working', 'asks you': 'asks you', 'is asking you a question': 'asks you', 'stopped, no report': 'stopped, no report',
  'stopped with no report': 'stopped, no report', 'stopped without a report': 'stopped, no report', 'reported': 'reported', 'new report': 'new report', finished: 'finished', 'not known': 'not known' };
export function wordCounts(statements) { const c = {}; for (const s of statements) { const w = WORD_OF[norm(s.says)]; if (w) c[w] = (c[w] || 0) + 1; } return c; }

// ---- the build: the Wasm pair's export screen(name, args) (ts-S6) after update(<the reader's data on the fixture>)
export const wasmJs = (ctx = {}) => ctx.wasmJs || (targets().build || {}).wasmJs || path.join(RW, 'app', 'src-tauri', 'front', 'wasm', 'picture.js');
export async function buildApi(js) {
  if (!fs.existsSync(js)) cannot('not built: no Wasm pair at ' + js);
  const mod = await import(pathToFileURL(js).href);
  if (typeof mod.screen !== 'function') cannot('the build has no screen export: none of the fourteen screens exists (ts-S6 adds screen(name, args))');
  mod.initSync({ module: fs.readFileSync(js.replace(/\.js$/, '_bg.wasm')) });
  return mod;
}
export function buildStatements(api, n, ctx = {}) {
  const o = ctx.opts || {}, b = targets().build || {}, file = n === '03' ? (o['screens-data-03'] || b.screensData03) : (o['screens-data'] || b.screensData);
  if (!file || !fs.existsSync(file)) cannot('no reader output on the screens fixture for screen ' + n + ' (--screens-data' + (n === '03' ? '-03' : '') + ' <file>, or targets.json build.screensData' + (n === '03' ? '03' : '') + ': the reader run on ' + FIXTURE_DIR + ' with now ' + new Date(n === '03' ? QUESTION_MS : READING_MS).toISOString() + ')');
  api.update(fs.readFileSync(file, 'utf8'));
  const out = JSON.parse(api.screen(n, JSON.stringify({ now: n === '03' ? QUESTION_MS : READING_MS, tzMinutes: TZ_MINUTES })));
  return Array.isArray(out) ? out : out.statements || [];
}
/** The frozen oracle; facts.json and expected.json must be the lines checks/oracle.sha256 holds. */
export function readOracle(dir = ORACLE_DIR) {
  const lines = fs.readFileSync(path.join(HERE, 'oracle.sha256'), 'utf8').split('\n').map((l) => l.split(/\s+\*?/));
  for (const name of ['facts.json', 'expected.json']) {
    const line = lines.find(([, n]) => n === ORACLE_NAME + '/' + name), p = path.join(dir, name);
    if (!line) cannot('checks/oracle.sha256 has no line for ' + ORACLE_NAME + '/' + name);
    if (!fs.existsSync(p)) cannot('not frozen: ' + p + ' does not exist');
    if (sha(fs.readFileSync(p)) !== line[0]) cannot(p + ' is not the frozen oracle (sha256 differs from checks/oracle.sha256)');
  }
  return JSON.parse(fs.readFileSync(path.join(dir, 'expected.json'), 'utf8'));
}
// ctx.expected is for planted cases in screens.test.mjs; run.mjs never sets it.
export async function screenCheck(n, ctx = {}) {
  const api = await buildApi(wasmJs(ctx)), want = (ctx.expected || readOracle()).screens[n];
  const miss = compare(want.statements, buildStatements(api, n, ctx));
  return { value: miss.length + ' of ' + want.statements.length + ' statements missing or with another mark' + (miss.length ? ' (' + miss.slice(0, 3).map((m) => m.id + ' "' + String(m.says).slice(0, 40) + '" ' + m.why).join('; ') + ')' : ''), pass: miss.length === 0 };
}
export async function wordsCheck(ctx = {}) {
  const api = await buildApi(wasmJs(ctx)), E = ctx.expected || readOracle(), bad = [];
  for (const n of NOW_SCREENS) {
    const want = wordCounts(E.screens[n].statements), got = wordCounts(buildStatements(api, n, ctx));
    for (const w of STATUS_WORDS) if ((want[w] || 0) !== (got[w] || 0)) bad.push(n + ' ' + w + ' ' + (got[w] || 0) + ' (oracle ' + (want[w] || 0) + ')');
  }
  return { value: bad.length + ' word counts differ' + (bad.length ? ' (' + bad.slice(0, 4).join('; ') + ')' : ''), pass: bad.length === 0 };
}

// ---- the fixture and the freeze
export function makeScreensFixture({ out = FIXTURE_DIR, repo, home } = {}) {
  if (!repo) throw new Error('--repo <the checkout whose session folders the picture read> is needed');
  const rec = makeMain({ out, now: READING_MS, repo, watch: repo, home, kind: 'screens', upTo: true });
  const app = copyAppRecords(home || os.homedir(), out);
  return writeManifest(out, { kind: 'screens', now: READING_MS, questionNow: QUESTION_MS, folders: rec.folders, appProfiles: app.profiles, appRecords: app.records,
    note: 'the session files and hook logs as they stood at the reading of the approved pictures (8 Dec 02:58:38 local), later lines left out; the app\'s records as copied when this was made (they hold only their latest state: an archived or finished mark may be later than the reading); settings.json and library/INDEX.md as they stood when copied; screen 03 is judged with now ' + new Date(QUESTION_MS).toISOString() });
}
export function freeze({ out = ORACLE_DIR, fixture = FIXTURE_DIR, facts = path.join(PICTURE, 'facts.json'), list = path.join(HERE, 'oracle.sha256') } = {}) {
  if (fs.existsSync(out) && fs.readdirSync(out).length) throw new Error(out + ' is not empty: an oracle is never written over');
  const fxRaw = fs.readFileSync(path.join(fixture, 'fixture.json')), fx = JSON.parse(fxRaw);
  if (Number(fx.now) !== READING_MS) throw new Error('the fixture\'s now is not the reading of the pictures');
  const raw = fs.readFileSync(facts), exp = { ...expected(JSON.parse(raw)), fixtureSha256: sha(fxRaw), factsSha256: sha(raw) };
  const expRaw = Buffer.from(JSON.stringify(exp, null, 1) + '\n');
  const have = fs.readFileSync(list, 'utf8'), add = [[raw, 'facts.json'], [expRaw, 'expected.json']].map(([b, n]) => sha(b) + '  ' + ORACLE_NAME + '/' + n);
  for (const l of add) if (have.includes(l.split('  ')[1])) throw new Error('checks/oracle.sha256 already names ' + l.split('  ')[1]);
  fs.mkdirSync(out, { recursive: true }); fs.writeFileSync(path.join(out, 'facts.json'), raw); fs.writeFileSync(path.join(out, 'expected.json'), expRaw);
  fs.writeFileSync(list, have.replace(/\n?$/, '\n') + add.join('\n') + '\n');
  return { out, lines: add, fixtureSha256: exp.fixtureSha256 };
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const a = process.argv.slice(2), o = {}; for (let i = 0; i < a.length; i++) if (a[i].startsWith('--')) { const k = a[i].slice(2); o[k] = a[i + 1] && !a[i + 1].startsWith('--') ? a[++i] : true; }
  try {
    if (o['make-fixture']) { const r = makeScreensFixture({ out: path.resolve(String(o['make-fixture'] === true ? FIXTURE_DIR : o['make-fixture'])), repo: o.repo && path.resolve(String(o.repo)) }); console.log('screens fixture: ' + r.files.length + ' files, now ' + new Date(r.now).toISOString() + ', app records ' + r.appRecords); }
    else if (o.freeze) { const r = freeze({ out: o.freeze === true ? ORACLE_DIR : path.resolve(String(o.freeze)), ...(o.facts ? { facts: path.resolve(String(o.facts)) } : {}) }); console.log('frozen at ' + r.out + '; fixture.json ' + r.fixtureSha256 + '\n' + r.lines.join('\n')); }
    else { const E = expected(JSON.parse(fs.readFileSync(o.facts ? path.resolve(String(o.facts)) : path.join(ORACLE_DIR, 'facts.json'), 'utf8'))); for (const [n, s] of Object.entries(E.screens)) { const c = {}; for (const x of s.statements) c[x.bind] = (c[x.bind] || 0) + 1; console.log(n, s.check, s.statements.length, JSON.stringify(c)); } console.log('shared', E.shared.length); }
  } catch (e) { console.log('FAIL screens-oracle found ' + (e && e.message ? e.message : e)); process.exit(1); }
}

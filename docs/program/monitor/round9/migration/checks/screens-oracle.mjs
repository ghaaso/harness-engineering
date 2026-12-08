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
import { run, sleep } from './lib.mjs';                                 // C-101.b and C-116 (ts-S22)
import { live, stopTarget, untilLive, fill } from './drive.mjs';
import { readerCmd } from './data.mjs';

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

// ---- C-101.b What needs him is in view (ts-S22; CHECKS.md 3.J as ts-S1 wrote it; SRS R-001; owner: r58-1012)
// The build on the screens fixture, 1870 x 1050, Now. Pass: the block of what needs him (the headline and its buttons, or
// "No session is asking you a question") lies within the first 1,050 px of the page. The floor is the picture's and the use's
// (picture 01 draws the block first; Now is for seeing what needs him without scrolling), never the old tool's page height.
// What the check reads on the page: the block is the element named "What needs you" (aria-label, ts-S8's screen-now.js);
// its headline is the block's h2, its buttons those of the first element after the headline that holds any; with no
// headline, the smallest element whose text holds the words below. Measured with the window and #stage scrolled to the top.
export const FOLD_PX = 1050;
export const NONE_ASKING = 'No session is asking you a question';
// in the page (sent whole; it uses nothing from outside itself)
export function needsBlock(none) {
  try { window.scrollTo(0, 0); } catch (e) { /* a page that cannot scroll is at its top */ }
  const sg = document.getElementById('stage'); if (sg) sg.scrollTop = 0;
  const norm = (s) => String(s || '').replace(/\s+/g, ' ').trim();
  const shown = (e) => { const r = e.getBoundingClientRect(); if (r.width < 1 || r.height < 1) return false; for (let x = e; x && x.nodeType === 1; x = x.parentNode) { const s = getComputedStyle(x); if (s.display === 'none' || s.visibility === 'hidden' || Number(s.opacity) === 0) return false; } return true; };
  const span = (els) => { let t = Infinity, b = -Infinity; for (const e of els) { const r = e.getBoundingClientRect(); t = Math.min(t, r.top + window.scrollY); b = Math.max(b, r.bottom + window.scrollY); } return { top: Math.round(t), bottom: Math.round(b), shown: els.every(shown), viewH: window.innerHeight }; };
  const sec = document.querySelector('[aria-label="What needs you"]'), h2 = sec && sec.querySelector('h2');
  if (h2) {
    let btns = [];
    for (let x = h2.nextElementSibling; x && !btns.length; x = x.nextElementSibling) btns = x.tagName === 'BUTTON' ? [x] : Array.from(x.querySelectorAll('button'));
    if (!btns.length) return { kind: 'headline', text: norm(h2.textContent).slice(0, 80), why: 'the headline has no buttons' };
    return { kind: 'headline', text: norm(h2.textContent).slice(0, 80), ...span([h2, ...btns]) };
  }
  let at = null;
  for (const e of document.querySelectorAll('body *')) if (norm(e.textContent).includes(none) && !Array.from(e.children).some((c) => norm(c.textContent).includes(none))) { at = e; break; }
  if (!at) return { why: 'neither a headline in the block named "What needs you" nor "' + none + '" on the page' };
  return { kind: 'none asking', text: norm(at.textContent).slice(0, 80), ...span([at]) };
}
/** m: what needsBlock measured. Pass: shown, and from the page's top (0) to at most FOLD_PX. */
export function judgeNeedsInView(m) {
  if (!m || m.why) return { value: 'no block of what needs him on Now (' + ((m && m.why) || 'nothing measured') + ')', pass: false };
  const where = (m.kind === 'headline' ? 'the headline "' + m.text + '" and its buttons' : '"' + m.text + '"') + ' at ' + m.top + ' to ' + m.bottom + ' px';
  if (!m.shown) return { value: where + ', not shown', pass: false };
  return { value: where + ' (the first ' + FOLD_PX + ' px)', pass: m.top >= 0 && m.bottom <= FOLD_PX };
}
export async function c101b(ctx = {}) {
  const { d } = await live(ctx, ctx.screensFixture || FIXTURE_DIR);
  try {
    if ((await untilLive(d, (s) => s && s.live && s.sessions > 0, 90e3, { step: 300 })) === null) return { value: 'the live page showed no data in 90 s', pass: false };
    if (d.w !== 1870 || d.h !== FOLD_PX) await d.size(1870, FOLD_PX);
    await d.set({ page: 'now', level: 0 }, 1500); await d.paint();
    const probe = '(' + needsBlock.toString() + ')(' + JSON.stringify(NONE_ASKING) + ')', t0 = Date.now();
    let m = null;
    for (;;) { m = await d.js(probe); if (!m || !m.why || Date.now() - t0 > 30e3) break; await sleep(500); }   // the block draws once the Wasm screen is read
    return judgeNeedsInView(m);
  } finally { await stopTarget(); }
}

// ---- C-116 Anyone's Claude Code (ts-S22; CHECKS.md 3.J as ts-S1 wrote it; SRS R-103, R-097, R-098; owner: r58-1012)
// Each screen on a copy of the screens fixture with, in turn, the hook logs, the app's records, the state files and the
// briefs' token limits removed. Pass: 0 errors and 0 panics (the reader's run, the Wasm pair's update and screen); every
// statement the oracle rests on the removed source is not known or absent, never a value; the others as C-101 to C-114.
// The fixture's parts (rel: its path under the fixture, with /):
//   sessions     home/.claude/projects/...                 Claude Code's own files: never removed (the briefs only edited)
//   hook logs    repo/.claude/logs/...                      the harness's hooks' logs
//   app records  home/AppData/Local/Claude-Data/...         the desktop app's records
//   cache        home/AppData/Local/<anything else>         the program's own cache (written by earlier runs): no source, never
//                                                           copied, so no removed source comes back from it
//   state files  every other file (repo/.claude/settings.json, repo/library/INDEX.md, a home settings file)
export function partOf(rel) {
  const r = String(rel).split(path.sep).join('/');
  if (r === 'fixture.json') return 'fixture';
  if (r.startsWith('home/.claude/projects/')) return 'sessions';
  if (r.startsWith('repo/.claude/logs/')) return 'hook logs';
  if (r.startsWith('home/AppData/Local/Claude-Data/')) return 'app records';
  if (r.startsWith('home/AppData/')) return 'cache';
  return 'state files';
}
// the part a whole folder lies in, or null when its files may be of several parts
function dirPart(r) {
  if (r === 'repo/.claude/logs' || r.startsWith('repo/.claude/logs/')) return 'hook logs';
  if (r === 'home/AppData/Local/Claude-Data' || r.startsWith('home/AppData/Local/Claude-Data/')) return 'app records';
  if (r.startsWith('home/AppData/Local/')) return 'cache';
  return null;
}
// A brief's cap, as the harness writes it ("token limit 4 M (expected ...)"): the rest of that line goes with it.
export const LIMIT_LINE = /token limit\W{0,3}\d[^\n]*/gi;
const LIMIT_ANY = /token limit\W{0,3}\d/i;
const stripStrings = (v) => (typeof v === 'string' ? v.replace(LIMIT_LINE, '') : Array.isArray(v) ? v.map(stripStrings) : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, stripStrings(x)])) : v);
/** A session file's text with every brief's cap line taken out of every string of every record (a line that is not JSON stays). */
export function stripLimits(text) {
  return text.split('\n').map((l) => { if (!LIMIT_ANY.test(l)) return l; try { return JSON.stringify(stripStrings(JSON.parse(l))); } catch { return l; } }).join('\n');
}
// What rests on a source is read from the oracle's own record of each statement ("how it is known"). A statement whose record
// names a second source does not rest on the removed one alone and is judged as C-101 to C-114.
//   hook logs    only a field of a log record rests on the logs: the refusals, their words and what each did next are read
//                from the transcript as well (R-097: "read from the transcript for anyone's hooks"); a count bound at-least
//                (the logs' count) is bound by its words alone, as the transcript's count may be smaller (R-097's floor)
//   app records  "the app's record", unless the record names another way to know it ("or its last report", "which agree")
//   state files  a record that names the settings, the record book's index or a state file (none of the oracle's does)
//   briefs       the brief's "token limit N M" line, or the caps in the briefs (R-098: else "No cap ... in its records")
export const REMOVALS = [
  { name: 'the hook logs', part: 'hook logs', rests: (r) => /\blog record\b/.test(r), loosen: (s) => (s.bind === 'at-least' ? { ...s, bind: 'pattern' } : s) },
  { name: "the app's records", part: 'app records', rests: (r) => /\bapp's record/.test(r) && !/\bor\b|which agree/.test(r) },
  { name: 'the state files', part: 'state files', rests: (r) => /settings|index\.md|state file/.test(r) },
  { name: "the briefs' token limits", part: null, strip: true, rests: (r) => /token limit\W{0,3}\d|caps? in (?:their|its) briefs?/.test(r) },
];
const restsOn = (rm, s) => rm.rests(norm(s.record || ''));
/** A copy of the fixture at out without the removal's part (and never the cache): files hard-linked (copied across drives), a
 *  stripped session file written new with its times kept. Nothing is ever written into the fixture. */
export function copyWithout(fx, rm, out) {
  let files = 0, stripped = 0;
  const walkCopy = (rel) => {
    for (const e of fs.readdirSync(path.join(fx, rel), { withFileTypes: true })) {
      const r = rel ? rel + '/' + e.name : e.name, src = path.join(fx, r), dst = path.join(out, r);
      if (e.isDirectory()) { const p = dirPart(r); if (p === 'cache' || (p && p === rm.part)) continue; walkCopy(r); continue; }
      if (!e.isFile()) continue;
      const part = partOf(r); if (part === 'cache' || part === rm.part) continue;
      fs.mkdirSync(path.dirname(dst), { recursive: true });
      if (rm.strip && part === 'sessions' && r.endsWith('.jsonl')) {
        const text = fs.readFileSync(src, 'utf8');
        if (LIMIT_ANY.test(text)) { const st = fs.statSync(src); fs.writeFileSync(dst, stripLimits(text)); fs.utimesSync(dst, st.atime, st.mtime); files++; stripped++; continue; }
      }
      try { fs.linkSync(src, dst); } catch { fs.copyFileSync(src, dst); }
      files++;
    }
  };
  walkCopy('');
  return { files, stripped };
}
/** E: the oracle; rm: a removal; got: { '01': [statements] } of the screens that answered. The ids missing and the ids said. */
export function judgeRemoval(E, rm, got) {
  const missing = [], said = [];
  for (const [n, sc] of Object.entries(E.screens)) {
    const g = got[n]; if (!g) continue;                                   // a screen that did not answer is an error, counted apart
    const gone = sc.statements.filter((s) => restsOn(rm, s)), need = sc.statements.filter((s) => !restsOn(rm, s)).map((s) => (rm.loosen ? rm.loosen(s) : s));
    for (const m of compare(need, g)) missing.push(m.id);
    for (const e of gone) if (g.some((x) => matches(e, x) && x.how !== 'not known')) said.push(e.id);
  }
  return { missing: missing.sort(), said: said.sort() };
}
// ctx.screensFixture and ctx.expected are for planted cases in screens.test.mjs; run.mjs sets neither.
export async function c116(ctx = {}) {
  const js = wasmJs(ctx); await buildApi(js);                             // no screen export: the check cannot run, with that reason
  const E = ctx.expected || readOracle(), fx = ctx.screensFixture || FIXTURE_DIR, cmd = readerCmd({ opts: ctx.opts || {} });
  if (!fs.existsSync(path.join(fx, 'fixture.json'))) cannot('no screens fixture at ' + fx + ' (screens-oracle.mjs --make-fixture)');
  const rows = []; let bad = 0;
  for (const [i, rm] of REMOVALS.entries()) {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-c116-')), errors = [], got = {};
    try {
      copyWithout(fx, rm, dir);
      const v = { home: path.join(dir, 'home'), repo: path.join(dir, 'repo'), logs: path.join(dir, 'repo', '.claude', 'logs') }, data = {};
      for (const [key, now] of [['screens-data', READING_MS], ['screens-data-03', QUESTION_MS]]) {
        const r = run(fill(cmd, { ...v, now }), [], { shell: true, timeout: 600e3, env: { USERPROFILE: v.home, HOME: v.home, CLAUDE_CONFIG_DIR: path.join(v.home, '.claude') } });
        if (r.missing || r.code !== 0) { errors.push('the reader (now ' + new Date(now).toISOString() + ') exit ' + r.code + ': ' + String(r.err || '').trim().split('\n').slice(-1)[0].slice(0, 160)); continue; }
        try { JSON.parse(r.out); } catch { errors.push('the reader (now ' + new Date(now).toISOString() + ') printed no JSON'); continue; }
        data[key] = path.join(dir, key + '.json'); fs.writeFileSync(data[key], r.out);
      }
      const mod = await import(pathToFileURL(js).href + '?c116=' + i + '-' + Date.now());   // a fresh instance: a panic in one removal never carries over
      mod.initSync({ module: fs.readFileSync(js.replace(/\.js$/, '_bg.wasm')) });
      for (const s of SCREENS) {
        if (!data[s.n === '03' ? 'screens-data-03' : 'screens-data']) continue;
        try { got[s.n] = buildStatements(mod, s.n, { opts: data }); } catch (e) { errors.push('screen ' + s.n + ': ' + String((e && e.message) || e).split('\n')[0].slice(0, 160)); }
      }
    } finally { fs.rmSync(dir, { recursive: true, force: true }); }
    const j = judgeRemoval(E, rm, got), fail = errors.length + j.missing.length + j.said.length;
    if (fail) bad++;
    rows.push(rm.name + ' removed: ' + errors.length + ' errors' + (errors.length ? ' (' + errors.slice(0, 2).join('; ') + ')' : '') + ', ' + j.said.length + ' said with a value' + (j.said.length ? ' (' + j.said.slice(0, 4).join(', ') + ')' : '') + ', ' + j.missing.length + ' missing' + (j.missing.length ? ' (' + j.missing.slice(0, 4).join(', ') + ')' : ''));
  }
  return { value: bad + ' of ' + REMOVALS.length + ' removals fail: ' + rows.join('; '), pass: bad === 0 };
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

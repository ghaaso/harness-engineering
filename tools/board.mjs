// tools/board.mjs: builds the generated parts of the library board from the journal (audit L03; audit 2 M04, M07, M10, M12
// of library/AUDIT-2-2026-12-04.md).
//
//   node tools/board.mjs            rewrite the generated files (only a file that changed is written)
//   node tools/board.mjs --check    read-only: exit 1 if a generated file is stale, a hand-written line names a superseded
//                                   record, or a part is over its cap in bytes; prints the bytes and the share of records
//                                   whose words are on the board
//   node tools/board.mjs --print    print the start part and the list of generated files, write nothing
//   options: --root <dir> (a checkout other than the one holding this file), --cap <bytes> (the start part's cap)
//
// The board is two parts (M07). What every session needs at its start: the look-up table (hand-written, `library/INDEX.md`),
// the owner's newest rulings and the NEXT task (generated, `library/board/START.md`); the start hook carries these. Sections
// read on demand, in `library/board/`: the current records of sessions by kind (rulings, facts, results, status, hypotheses,
// mistakes, corrections, pointers), the open tasks, and a directory of the journal files; `library/KNOWN-GAPS.md` is
// hand-written. Hand-written: only INDEX.md (the table) and KNOWN-GAPS.md; `--check` refuses a line of them that names a
// superseded record. Generated: everything in `library/board/`, one line per record from the first sentence of its claim
// (no new field), newest first, in pages. M12: the generated files are not tracked (.gitignore), so an append leaves
// nothing changed for the next session to commit; they are rebuilt after every append and on demand (`node tools/board.mjs`).
//
// Caps, computed (M07). A session that does not know where a record is searches by word: the broad lookup, measured at
// 12,404 bytes (fix C, library/lookup.sh; about 3 K tokens). The start part is read by every session at every start and
// compaction, so it is held to what ONE search costs: it has paid back the first time the table, a ruling or NEXT saves that
// search. The start hook's own lines (head, rules, the warning of unsaved journal files) are inside the same budget, so the
// start part is BROAD_LOOKUP - HOOK_LINES. A section is read instead of the search for the same thing and is held to the same
// bound, so a kind with more lines than fit goes on to the next page. The break-even assumes a session saves at least one
// broad search through the start part; how many sessions do is not measured.
//
// Open tasks (M04, M06): taskState and asList of tools/journal-rules.mjs read `closes` exactly as the journal tool does. NEXT
// is the newest open task of a session (not one read from a document); the open list puts the tasks of sessions first, then
// those read from documents (marked, their state not asked), each newest first.
// Reader-written records (library/reader-prefixes.txt, M10) are marked and left out of the kind sections: their files are rows
// of the directory with search words, and their open tasks are in the open list.
// Library use: import { buildBoard, updateBoard, checkBoard, startPart, recordsWithWords } from './board.mjs'. A caller that
// runs this after an append must not let a failure undo the append (updateBoard returns { ok:false, error }).
import { readFileSync, writeFileSync, readdirSync, renameSync, existsSync, unlinkSync, mkdirSync, realpathSync } from 'node:fs';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { taskState, asList } from './journal-rules.mjs';

export const BROAD_LOOKUP = 12404;                      // bytes of one broad lookup (fix C)
export const HOOK_LINES = 1700;                         // bytes the start hook adds around the board (its fixed lines, up to six file names)
export const START_CAP = BROAD_LOOKUP - HOOK_LINES;     // the start part: table + newest rulings + NEXT
export const SECTION_CAP = BROAD_LOOKUP;                // one page of a section, and INDEX.md, and KNOWN-GAPS.md
export const CAP = START_CAP;
const SHORT_MAX = 150;                                  // characters of a claim's first sentence on a board line
const HEAD_RESERVE = 700;                               // bytes a page's header may take
const BOARD_DIR = 'library/board';
const ID_RE = /^([a-z0-9]+)-(\d{4,})$/;
const pad = (n) => String(n).padStart(4, '0');
const canon = (prefix, n) => `${prefix}-${pad(n)}`;
const bytes = (s) => Buffer.byteLength(s, 'utf8');
const KIND_ORDER = ['ruling', 'fact', 'result', 'status', 'hypothesis', 'mistake', 'open', 'adjudication', 'pointer'];
const SECTION_NAME = { ruling: 'rulings', fact: 'facts', result: 'results', status: 'status', hypothesis: 'hypotheses', mistake: 'mistakes', open: 'open', adjudication: 'corrections', pointer: 'pointers' };
const SECTION_TITLE = { ruling: 'Rulings', fact: 'Facts', result: 'Results', status: 'Status records', hypothesis: 'Hypotheses', mistake: 'Mistakes', open: 'Open tasks', adjudication: 'Corrections decided by the top session', pointer: 'Pointers' };
const READ_MARK = '[read from a document] ';            // the mark library/lookup.sh prints
const NOISE = /^[\d\s.,%×x+/-]+$|^[a-z][a-z0-9]*-\d{4,}$/; // a bare number or a record id: no use as a word to search for
const STOP = new Set(('about above after again against all also and any are because been before being below between both but can could did does ' +
  'doing down during each few for from further had has have having her here hers him his how into its itself just more most not now off once ' +
  'only other our out over own same she should some such than that the their them then there these they this those through too under until ' +
  'very was were what when where which while who whom why will with would you your one two three four five six seven eight nine ten no yes ' +
  'record records session sessions owner owner\'s says said made make makes used use uses using new old per via not none every').split(/\s+/));
const E_PREFIX = 'docs/program/evidence/harness-method-status-2026-11-18/';
const R_PREFIX = 'docs/program/evidence/round3-2026-11-18/';

// ---- the journal ----
export function readJournal(root) {
  const base = join(root, 'library', 'journal');
  const files = [];
  const bad = [];
  if (!existsSync(base)) return { files, records: [], bad };
  const records = [];
  for (const d of readdirSync(base).sort()) {
    let names;
    try { names = readdirSync(join(base, d)); } catch { continue; }
    for (const f of names.sort()) {
      if (!f.endsWith('.jsonl')) continue;
      const rel = `${d}/${f.slice(0, -'.jsonl'.length)}`;
      files.push(rel);
      const text = readFileSync(join(base, d, f), 'utf8');
      let ln = 0;
      for (const line of text.split(/\r?\n/)) {
        ln++;
        if (!line.trim()) continue;
        let o;
        try { o = JSON.parse(line); } catch { bad.push(`${rel}.jsonl line ${ln}`); continue; }
        const m = o && typeof o.id === 'string' ? ID_RE.exec(o.id) : null;
        if (!m) { bad.push(`${rel}.jsonl line ${ln}`); continue; }
        records.push({ o, file: rel, prefix: m[1], n: Number(m[2]), id: canon(m[1], Number(m[2])) });
      }
    }
  }
  return { files, records, bad };
}

// Records that no other record supersedes (a list field written as a string counts: asList).
export function currentOf(records) {
  const gone = new Set();
  for (const r of records) for (const s of asList(r.o.supersedes)) {
    const m = ID_RE.exec(String(s));
    if (m) gone.add(canon(m[1], Number(m[2])));
  }
  return records.filter((r) => !gone.has(r.id));
}

// library/reader-prefixes.txt (M10): one extended regular expression a line, matched against a whole prefix; null if none.
export function readerPattern(root) {
  try {
    const pats = readFileSync(join(root, 'library', 'reader-prefixes.txt'), 'utf8').split(/\r?\n/).map((l) => l.trim()).filter((l) => l && !l.startsWith('#'));
    return pats.length ? new RegExp('^(' + pats.join('|') + ')$') : null;
  } catch { return null; }
}

// The ids a text names: every id, and every id of a run "a-0001 to 0009" / "a-0001 to a-0009".
export function namedIn(text) {
  const named = new Set();
  for (const m of text.matchAll(/\b([a-z][a-z0-9]*)-(\d{4,})\b/g)) named.add(canon(m[1], Number(m[2])));
  for (const m of text.matchAll(/\b([a-z][a-z0-9]*)-(\d{4,}) to (?:\1-)?(\d{4,})\b/g)) {
    const a = Number(m[2]), b = Number(m[3]);
    if (b >= a && b - a < 100000) for (let n = a; n <= b; n++) named.add(canon(m[1], n));
  }
  return named;
}

// ---- the short form of a claim: its first sentence ----
const ABBREV = /(?:\b(?:e\.g|i\.e|vs|etc|fig|figs|no|nr|approx|cf|al|ca|st|dr|mr|mrs|ms|inc|ltd)|(?:^|\s)[A-Za-z])$/i;
export function firstSentence(claim, max = SHORT_MAX) {
  const s = String(claim ?? '').replace(/\s+/g, ' ').trim();
  const parts = [];
  let start = 0;
  for (const m of s.matchAll(/[.!?]+(?=\s+[A-Z0-9`"'(\[]|$)/g)) {
    const end = m.index + m[0].length;
    if (ABBREV.test(s.slice(start, m.index))) continue;
    parts.push(s.slice(start, end)); start = end + 1;
    if (start >= s.length) break;
  }
  if (start < s.length) parts.push(s.slice(start));
  let out = parts.length ? parts[0] : s;
  for (let i = 1; i < parts.length && out.length < 60; i++) out += ' ' + parts[i];
  out = out.replace(/[.!?]+$/, '').trim();
  if (out.length > max) {
    const cut = out.slice(0, max - 1);
    const sp = cut.lastIndexOf(' ');
    out = (sp > max * 0.5 ? cut.slice(0, sp) : cut).replace(/[\s,;:(\-–]+$/, '') + '…';
  }
  return out;
}

// ---- words to search for (the directory) ----
function topWords(recs, limit) {
  const count = new Map();
  const bump = (w, k = 1) => count.set(w, (count.get(w) || 0) + k);
  let withHandles = 0;
  for (const r of recs) {
    const hs = (Array.isArray(r.o.handles) ? r.o.handles : []).map((h) => String(h).trim().toLowerCase()).filter((h) => h && !NOISE.test(h));
    if (hs.length) withHandles++;
    for (const h of new Set(hs)) bump(h, 3);
  }
  for (const r of recs) {
    if (Array.isArray(r.o.handles) && r.o.handles.length) continue;
    const seen = new Set();
    for (const w of String(r.o.claim || '').toLowerCase().match(/[a-z][a-z0-9-]{3,}/g) || []) {
      if (STOP.has(w) || NOISE.test(w) || /^\d/.test(w) || seen.has(w)) continue;
      seen.add(w); bump(w);
    }
  }
  const rank = [...count.entries()].filter(([, c]) => c >= 2 || withHandles === 0 || recs.length === 1).sort((a, b) => b[1] - a[1]);
  const out = [];
  let size = 0;
  for (const [w] of rank) {
    const t = w.length > 28 ? w.slice(0, 27) + '…' : w;
    if (out.length >= limit || size + t.length > 90) continue;
    out.push(t); size += t.length + 2;
  }
  return out;
}

function shortEvidence(p) {
  let s = String(p).replace(/#.*$/, '').replace(/^\.\//, '');
  if (s.startsWith(E_PREFIX)) s = 'E:' + s.slice(E_PREFIX.length);
  else if (s.startsWith(R_PREFIX)) s = 'R:' + s.slice(R_PREFIX.length);
  return s;
}

// ---- pages ----
// Lines in pages of at most SECTION_CAP bytes (the header of a page included). Returns [[line, ...], ...], at least one page.
function paginate(lines, headBytes = HEAD_RESERVE) {
  const pages = [[]];
  let used = headBytes;
  for (const l of lines) {
    const b = bytes(l) + 1;
    if (used + b > SECTION_CAP && pages[pages.length - 1].length) { pages.push([]); used = headBytes; }
    pages[pages.length - 1].push(l); used += b;
  }
  return pages;
}
const pageName = (name, i) => (i === 0 ? `${name}.md` : `${name}-${i + 1}.md`);
// One section as files: Map relative path -> text.
function renderPages(files, name, title, intro, lines, tableHead = []) {
  const pages = paginate(lines, HEAD_RESERVE + tableHead.reduce((a, l) => a + bytes(l) + 1, 0));
  pages.forEach((pg, i) => {
    const head = [
      `# ${title} (generated by \`node tools/board.mjs\` from the journal; edit nothing here)${pages.length > 1 ? `, page ${i + 1} of ${pages.length}` : ''}`,
      intro + (pages.length > 1 ? ` Pages: ${pages.map((_, j) => `\`${pageName(name, j)}\``).join(', ')}.` : ''),
      '',
      ...tableHead,
    ];
    files.set(`${BOARD_DIR}/${pageName(name, i)}`, [...head, ...pg, ''].join('\n'));
  });
  return pages.length;
}

// ---- the board ----
const ROOT_DEFAULT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const handFiles = (root) => ({ index: join(root, 'library', 'INDEX.md'), gaps: join(root, 'library', 'KNOWN-GAPS.md') });
const readOrNull = (f) => { try { return readFileSync(f, 'utf8'); } catch { return null; } };
const newestFirst = (a, b) => String(b.o.date || '').localeCompare(String(a.o.date || '')) || (a.file < b.file ? 1 : a.file > b.file ? -1 : 0) || b.n - a.n;

// The look-up table of INDEX.md: the lines under "## Before you do this" up to the next "## " (trailing blanks dropped).
export function tableOf(indexText) {
  const lines = String(indexText || '').split(/\r?\n/);
  const t0 = lines.findIndex((l) => /^## Before you do this/.test(l));
  if (t0 < 0) return [];
  let t1 = lines.findIndex((l, i) => i > t0 && /^## /.test(l));
  if (t1 < 0) t1 = lines.length;
  const rows = lines.slice(t0 + 1, t1);
  while (rows.length && !rows[rows.length - 1].trim()) rows.pop();
  return rows;
}

function viewOf(root, journal) {
  const ts = taskState(journal.records.map((r) => r.o));
  const readerRe = readerPattern(root);
  const isReader = (r) => !!readerRe && readerRe.test(r.prefix);
  const cur = journal.records.filter((r) => !ts.superseded.has(r.id));
  const sessions = cur.filter((r) => !isReader(r));
  const openOf = (list) => list.filter((r) => ts.isOpen(r.id)).sort(newestFirst);
  return { ts, isReader, cur, sessions, openSessions: openOf(sessions), openReaders: openOf(cur.filter(isReader)), hasReaders: !!readerRe };
}

const lineOf = (r, mark = '') => `- ${r.id} [${r.o.status || '-'}] ${r.o.date || '-'} ${mark}${firstSentence(r.o.claim)}`;

// The start part: the owner's newest rulings and the NEXT task, as lines the start hook carries, within START_CAP with the table.
export function startPart(root = ROOT_DEFAULT, journal = readJournal(root), view = viewOf(root, journal)) {
  const index = readOrNull(handFiles(root).index);
  const table = tableOf(index);
  const tableBytes = table.reduce((a, l) => a + bytes(l) + 1, 0);
  const rulings = view.sessions.filter((r) => r.o.kind === 'ruling').sort(newestFirst);
  const next = view.openSessions[0];
  const nOpenS = view.openSessions.length, nOpenR = view.openReaders.length;
  const nextLine = next
    ? `0. NEXT ${next.id} [open] ${next.o.date || '-'} ${firstSentence(next.o.claim, 260)} (${nOpenS} open tasks of sessions and ${nOpenR} read from documents that no later record closes: ${BOARD_DIR}/open.md)`
    : `0. NEXT (no open task of a session that no later record closes; ${nOpenR} read from documents: ${BOARD_DIR}/open.md)`;
  const more = `More, one section each, read on demand (${BOARD_DIR}/): rulings, facts, results, status, hypotheses, mistakes, open, corrections, pointers, files; hand-written: library/KNOWN-GAPS.md.`;
  const heading = (k) => `The owner's newest rulings (${k} of ${rulings.length}; all of them, newest first: ${BOARD_DIR}/rulings.md):`;
  let budget = START_CAP - tableBytes - bytes(nextLine) - bytes(more) - bytes(heading(rulings.length)) - 3;
  const shown = [];
  for (const r of rulings) {
    const l = lineOf(r);
    if (budget - bytes(l) - 1 < 0) break;
    shown.push(l); budget -= bytes(l) + 1;
  }
  const body = [heading(shown.length), ...shown, nextLine, more];
  const total = tableBytes + body.reduce((a, l) => a + bytes(l) + 1, 0);
  return { table, tableBytes, body, bodyBytes: total - tableBytes, bytes: total, rulingsShown: shown.length, rulings: rulings.length, next: next ? next.id : null, openSessions: nOpenS, openReaders: nOpenR };
}

function directoryRows(journal, view) {
  const curIds = new Set(view.cur.map((r) => r.id));
  const rows = [];
  for (const file of [...journal.files].reverse()) {
    const recs = journal.records.filter((r) => r.file === file);
    const kinds = new Map();
    for (const r of recs) kinds.set(r.o.kind, (kinds.get(r.o.kind) || 0) + 1);
    const kindText = KIND_ORDER.filter((k) => kinds.has(k)).map((k) => `${kinds.get(k)} ${k}`).join(', ') || '-';
    const dates = recs.map((r) => String(r.o.date || '')).filter(Boolean).sort();
    const range = dates.length ? (dates[0] === dates[dates.length - 1] ? dates[0] : `${dates[0]} to ${dates[dates.length - 1]}`) : '-';
    const ev = new Map();
    for (const r of recs) for (const e of new Set(asList(r.o.evidence).map(shortEvidence).filter(Boolean))) ev.set(e, (ev.get(e) || 0) + 1);
    const src = [...ev.entries()].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1)).slice(0, 2).map(([e]) => `\`${e}\``).join(', ') || '-';
    const nCur = recs.filter((r) => curIds.has(r.id)).length;
    rows.push(`| \`${file}.jsonl\` | ${recs.length}${nCur !== recs.length ? ` (${nCur} current)` : ''} | ${kindText} | ${range} | ${src} | ${topWords(recs, 6).join(', ') || '-'} |`);
  }
  return rows;
}

// Everything generated: Map relative path -> text, plus what the check reports.
export function buildBoard(root = ROOT_DEFAULT) {
  const journal = readJournal(root);
  const view = viewOf(root, journal);
  const start = startPart(root, journal, view);
  const files = new Map();
  const pagesOf = {};
  files.set(`${BOARD_DIR}/START.md`, [
    '# Board, start part (generated by `node tools/board.mjs` from the journal; edit nothing here)',
    'The look-up table is in `library/INDEX.md`. The start hook carries the table and everything below the marker line. Rules and how to add records: `library/README.md`.',
    '<!-- start -->',
    ...start.body, '',
  ].join('\n'));
  const kinds = new Set(view.cur.map((r) => r.o.kind));
  for (const kind of [...KIND_ORDER, ...[...kinds].filter((k) => !KIND_ORDER.includes(k)).sort()]) {
    const name = SECTION_NAME[kind] || kind, title = SECTION_TITLE[kind] || kind;
    let lines, intro;
    if (kind === 'open') {
      lines = [...view.openSessions.map((r) => lineOf(r)), ...view.openReaders.map((r) => lineOf(r, READ_MARK))];
      if (!lines.length) continue;
      intro = `Tasks (kind open) that no current record closes (\`closes\`, \`supersedes\`, or an adjudication for a proposed correction; \`taskState\` in tools/journal-rules.mjs), newest first: the ${view.openSessions.length} of sessions, then the ${view.openReaders.length} read from documents (their state was not asked). The whole record: \`bash library/lookup.sh -f <id>\`.`;
    } else {
      const recs = view.sessions.filter((r) => r.o.kind === kind).sort(newestFirst);
      if (!recs.length) continue;
      lines = recs.map((r) => lineOf(r));
      intro = `Current records (no record supersedes them) of the top session and its child sessions, ${recs.length} in all, newest first: id [status] date, the first sentence of the claim. Records read from documents are not here: see \`files.md\` and \`bash library/lookup.sh <word>\`. The whole record: \`bash library/lookup.sh -f <id>\`.`;
    }
    pagesOf[name] = renderPages(files, name, title, intro, lines);
  }
  const rows = directoryRows(journal, view);
  pagesOf.files = renderPages(files, 'files', 'Journal files',
    `${journal.files.length} files, ${journal.records.length} records, ${view.cur.length} current (not superseded), newest file first. "Written from" is the evidence the file's records cite most (\`E:\` = \`${E_PREFIX}\`, \`R:\` = \`${R_PREFIX}\`); "search it for" are their commonest handles. Records read from documents are marked on every lookup (read the place one cites before a decision rests on it, r57-0130). One record: \`bash library/lookup.sh -f <id>\`.`,
    rows, ['| File | Records | Kinds | Dates | Written from | Search it for |', '|---|---|---|---|---|---|']);
  // the hand-written files
  const hand = handFiles(root);
  const handText = { 'library/INDEX.md': readOrNull(hand.index), 'library/KNOWN-GAPS.md': readOrNull(hand.gaps) };
  return { journal, view, start, files, pagesOf, handText, bad: journal.bad };
}

// Hand-written lines that name a superseded record: [{ file, line, id, by }]
export function supersededNames(handText, ts) {
  const found = [];
  for (const [file, text] of Object.entries(handText)) {
    if (text == null) continue;
    text.split(/\r?\n/).forEach((l, i) => {
      const ids = new Set();
      for (const m of l.matchAll(/\b([a-z][a-z0-9]*)-(\d{4,})\b/g)) ids.add(canon(m[1], Number(m[2])));
      for (const m of l.matchAll(/\b([a-z][a-z0-9]*)-\d{4,} to (?:\1-)?(\d{4,})\b/g)) ids.add(canon(m[1], Number(m[2])));
      for (const id of ids) if (ts.superseded.has(id)) found.push({ file, line: i + 1, id, by: ts.superseded.get(id)[0] });
    });
  }
  return found;
}

// How many current records have their words, not only their id, on the board (M04; read by tools/library-coverage.mjs).
// A record's words are on the board when a line that starts with its id holds its first sentence. Universes: records of
// sessions, records read from documents (library/reader-prefixes.txt), all current records; a task that a later record
// closes (taskState) is not counted (closedTasks says how many).
export function recordsWithWords(root = ROOT_DEFAULT, built = buildBoard(root)) {
  const lineById = new Map();
  const add = (text) => { for (const l of String(text || '').split(/\r?\n/)) { const m = /^- ([a-z0-9]+-\d{4,}) /.exec(l); if (m) lineById.set(m[1], (lineById.get(m[1]) || '') + '\n' + l); } };
  for (const t of built.files.values()) add(t);
  for (const t of Object.values(built.handText)) add(t);
  const tally = () => ({ total: 0, withWords: 0, byKind: {} });
  const out = { sessions: tally(), readers: tally(), all: tally(), closedTasks: 0 };
  for (const r of built.view.cur) {
    // a task that a later record closes is not on the board by design: it is left out of the count, and counted apart
    if (r.o.kind === 'open' && !built.view.ts.isOpen(r.id)) { out.closedTasks++; continue; }
    const has = (lineById.get(r.id) || '').includes(firstSentence(r.o.claim)) && firstSentence(r.o.claim) !== '';
    for (const u of [built.view.isReader(r) ? out.readers : out.sessions, out.all]) {
      u.total++; if (has) u.withWords++;
      const k = (u.byKind[r.o.kind] ||= { total: 0, withWords: 0 });
      k.total++; if (has) k.withWords++;
    }
  }
  return out;
}

// ---- update and check ----
function writeAtomic(file, text) {
  const tmp = `${file}.tmp-${process.pid}`;
  writeFileSync(tmp, text);
  let err;
  for (let i = 0; i < 6; i++) {
    try { renameSync(tmp, file); return; } catch (e) { err = e; Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 50 * (i + 1)); }
  }
  try { unlinkSync(tmp); } catch {}
  throw err;
}
const strays = (root, files) => {
  try { return readdirSync(join(root, BOARD_DIR)).filter((n) => n.endsWith('.md') && !files.has(`${BOARD_DIR}/${n}`)); } catch { return []; }
};

export function updateBoard(root = ROOT_DEFAULT) {
  try {
    const b = buildBoard(root);
    mkdirSync(join(root, BOARD_DIR), { recursive: true });
    const wrote = [];
    for (const [rel, text] of b.files) {
      const f = join(root, rel);
      if (readOrNull(f) !== text) { writeAtomic(f, text); wrote.push(rel); }
    }
    for (const n of strays(root, b.files)) { try { unlinkSync(join(root, BOARD_DIR, n)); wrote.push(`${BOARD_DIR}/${n} (removed)`); } catch {} }
    return { ok: true, wrote, bytes: b.start.bytes, start: b.start, bad: b.bad };
  } catch (e) {
    return { ok: false, error: String(e && e.message || e) };
  }
}

const kb = (n) => n.toLocaleString('en-US');
export function checkBoard(root = ROOT_DEFAULT, cap = START_CAP) {
  const problems = [];
  let b;
  try { b = buildBoard(root); } catch (e) { return { ok: false, problems: [String(e && e.message || e)], bytes: 0 }; }
  const missing = [], stale = [];
  for (const [rel, text] of b.files) { const d = readOrNull(join(root, rel)); if (d === null) missing.push(rel); else if (d !== text) stale.push(rel); }
  const stray = strays(root, b.files);
  if (missing.length || stale.length || stray.length) {
    const parts = [];
    if (missing.length) parts.push(`${missing.length} missing (${missing.slice(0, 3).join(', ')}${missing.length > 3 ? ', ...' : ''})`);
    if (stale.length) parts.push(`${stale.length} stale (${stale.slice(0, 3).join(', ')}${stale.length > 3 ? ', ...' : ''})`);
    if (stray.length) parts.push(`${stray.length} left over (${stray.slice(0, 3).join(', ')})`);
    problems.push(`the generated files of library/board/ are not current: ${parts.join('; ')}`);
  }
  if (b.handText['library/INDEX.md'] === null) problems.push('library/INDEX.md is missing');
  else if (!b.start.table.length) problems.push('library/INDEX.md has no look-up table (a line "## Before you do this ...")');
  for (const f of ['library/INDEX.md', 'library/KNOWN-GAPS.md']) {
    const t = b.handText[f];
    if (t != null && bytes(t) > SECTION_CAP) problems.push(`${f} is ${kb(bytes(t))} bytes, over the ${kb(SECTION_CAP)} of one section (README "The board")`);
  }
  if (b.start.bytes > cap) problems.push(`the start part is ${kb(b.start.bytes)} bytes (table ${kb(b.start.tableBytes)} + rulings and NEXT ${kb(b.start.bodyBytes)}), over its cap of ${kb(cap)}: shorten the look-up table`);
  for (const [rel, text] of b.files) if (bytes(text) > SECTION_CAP) problems.push(`${rel} is ${kb(bytes(text))} bytes, over the ${kb(SECTION_CAP)} of one section`);
  for (const s of supersededNames(b.handText, b.view.ts).slice(0, 8)) problems.push(`${s.file} line ${s.line} names ${s.id}, which ${s.by} supersedes: name ${s.by}`);
  if (b.start.next && !b.view.ts.isOpen(b.start.next)) problems.push(`NEXT ${b.start.next} is not open`);
  const w = recordsWithWords(root, b);
  const pct = (u) => (u.total ? ((100 * u.withWords) / u.total).toFixed(1) : '0.0');
  const sizes = Object.entries(b.pagesOf).map(([n, p]) => `${n} ${p} page${p > 1 ? 's' : ''}`).join(', ');
  const idx = b.handText['library/INDEX.md'] == null ? 0 : bytes(b.handText['library/INDEX.md']);
  const summary = `current (start part ${kb(b.start.bytes)} of ${kb(cap)} bytes: table ${kb(b.start.tableBytes)}, ${b.start.rulingsShown} newest rulings and NEXT ${kb(b.start.bodyBytes)}; the start hook adds up to ${kb(HOOK_LINES)}, one broad lookup is ${kb(BROAD_LOOKUP)}; INDEX.md ${kb(idx)} bytes; sections of at most ${kb(SECTION_CAP)}: ${sizes})`;
  const wordsLine = `records whose words are on the board: ${kb(w.sessions.withWords)} of ${kb(w.sessions.total)} current records of sessions (${pct(w.sessions)} %); ${kb(w.readers.withWords)} of ${kb(w.readers.total)} read from documents (${pct(w.readers)} %, their open tasks and their file rows); ${kb(w.all.withWords)} of ${kb(w.all.total)} in all (${kb(w.closedTasks)} closed tasks not counted)`;
  return { ok: problems.length === 0, problems, bytes: b.start.bytes, summary, wordsLine, words: w, start: b.start, bad: b.bad };
}

// ---- command line ----
function isMain() {
  try {
    const a = realpathSync(resolve(process.argv[1])), b = realpathSync(fileURLToPath(import.meta.url));
    return process.platform === 'win32' ? a.toLowerCase() === b.toLowerCase() : a === b;
  } catch { return false; }
}
if (isMain()) {
  const argv = process.argv.slice(2);
  const opt = (n, d) => { const i = argv.indexOf(n); return i >= 0 ? argv[i + 1] : d; };
  const root = opt('--root', null) ? resolve(opt('--root')) : ROOT_DEFAULT;
  const cap = Number(opt('--cap', START_CAP));
  const warn = (bad) => { if (bad && bad.length) console.error(`board: ${bad.length} journal line(s) not read (not a record): ${bad.slice(0, 3).join('; ')}${bad.length > 3 ? '; ...' : ''}`); };
  if (argv.includes('--check')) {
    const r = checkBoard(root, cap);
    warn(r.bad);
    if (r.ok) { console.log(`board: ${r.summary}.`); console.log(`board: ${r.wordsLine}.`); process.exit(0); }
    for (const p of r.problems) console.log(`board: ${p}.`);
    if (r.wordsLine) console.log(`board: ${r.wordsLine}.`);
    console.log('board: run `node tools/board.mjs` to rewrite the generated files.');
    process.exit(1);
  } else if (argv.includes('--print')) {
    try {
      const b = buildBoard(root);
      console.log(b.start.table.join('\n')); console.log(''); console.log(b.start.body.join('\n')); console.log('');
      for (const [rel, text] of b.files) console.log(`${rel}  ${kb(bytes(text))} bytes`);
      warn(b.bad);
    } catch (e) { console.error(`board: ${e.message}`); process.exit(2); }
  } else {
    const r = updateBoard(root);
    if (!r.ok) { console.error(`board: ${r.error}`); process.exit(2); }
    warn(r.bad);
    console.log(r.wrote.length ? `board: wrote ${r.wrote.length} generated file(s) of library/board/ (start part ${kb(r.bytes)} of ${kb(cap)} bytes; not tracked).` : `board: nothing to change (start part ${kb(r.bytes)} of ${kb(cap)} bytes).`);
    if (r.bytes > cap) { console.log(`board: the start part is over its cap of ${kb(cap)} bytes.`); process.exit(1); }
  }
}

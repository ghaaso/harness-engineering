// tools/board.mjs: builds the generated parts of the library board from the journal (L03 of library/AUDIT-2026-12-04.md).
//
//   node tools/board.mjs            rewrite the generated parts (only a part that changed is written)
//   node tools/board.mjs --check    read-only: exit 1 if a generated part is stale or the board is over its cap
//   node tools/board.mjs --print    print the generated parts, write nothing
//   options: --root <dir> (a checkout other than the one holding this file), --cap <lines> (default 220)
//
// Two outputs, both derived only from library/journal/*/*.jsonl and the hand-written part of library/INDEX.md:
//  1. the block between the two marker lines in library/INDEX.md: every current record (not named in any
//     `supersedes`) that the hand-written part of the board names on no line, grouped by journal file and kind as id
//     runs ("r58-0001 to r58-0019") with search words from the records' `handles` (from the claims' commonest words
//     where a record has none). The hand-written part is the file without the block; "names" is the test of
//     tools/library-coverage.mjs: an id, or an id inside a run "a-0001 to 0009" or "a-0001 to a-0009".
//     Left out: records of the extractors (writer prefix x<digits>; the directory names their files) and a proposed
//     correction that an adjudication already closes (README rule 3: the board lists the adjudication).
//  2. library/JOURNAL-FILES.md (all of it): a row for every journal file: records, current records, kinds, dates, what
//     it was written from (the evidence paths its records cite most) and words to search it for.
// Ids are <prefix>-<digits>, four digits or more. Nothing here edits a journal file.
// `--check` also reports the board's length against its cap (README "The board": 220 lines).
// Library use: import { buildBoard, updateBoard, checkBoard } from './board.mjs'. A caller that runs this after an
// append must not let a failure undo the append (updateBoard throws nothing it can name: it returns { ok:false, error }).
import { readFileSync, writeFileSync, readdirSync, renameSync, existsSync, unlinkSync, realpathSync } from 'node:fs';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export const CAP = 220;
export const BEGIN = '<!-- board:generated:begin (written by `node tools/board.mjs` from the journal; edit nothing between the two marker lines; the hand-written board is everything outside them) -->';
export const END = '<!-- board:generated:end -->';
const BEGIN_RE = /^<!-- board:generated:begin\b.*-->\s*$/;
const END_RE = /^<!-- board:generated:end\b.*-->\s*$/;
const KIND_ORDER = ['ruling', 'fact', 'status', 'result', 'hypothesis', 'open', 'mistake', 'pointer', 'adjudication'];
const ID_RE = /^([a-z0-9]+)-(\d{4,})$/;
const pad = (n) => String(n).padStart(4, '0');
const canon = (prefix, n) => `${prefix}-${pad(n)}`;
const isExtractor = (prefix) => /^x\d+$/.test(prefix);
const E_PREFIX = 'docs/program/evidence/harness-method-status-2026-11-18/';
const R_PREFIX = 'docs/program/evidence/round3-2026-11-18/';
const NOISE = /^[\d\s.,%×x+/-]+$|^[a-z][a-z0-9]*-\d{4,}$/; // a bare number or a record id: no use as a word to search for
const STOP = new Set(('about above after again against all also and any are because been before being below between both but can could did does ' +
  'doing down during each few for from further had has have having her here hers him his how into its itself just more most not now off once ' +
  'only other our out over own same she should some such than that the their them then there these they this those through too under until ' +
  'very was were what when where which while who whom why will with would you your one two three four five six seven eight nine ten no yes ' +
  'record records session sessions owner owner\'s says said made make makes used use uses using new old per via not none every').split(/\s+/));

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

// Records that no other record supersedes.
export function currentOf(records) {
  const gone = new Set();
  for (const r of records) for (const s of Array.isArray(r.o.supersedes) ? r.o.supersedes : []) {
    const m = ID_RE.exec(String(s));
    if (m) gone.add(canon(m[1], Number(m[2])));
  }
  return records.filter((r) => !gone.has(r.id));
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

// ---- words ----
function topWords(recs, limit) {
  const count = new Map();
  const bump = (w, k = 1) => count.set(w, (count.get(w) || 0) + k);
  let withHandles = 0;
  for (const r of recs) {
    const hs = (Array.isArray(r.o.handles) ? r.o.handles : []).map((h) => String(h).trim().toLowerCase()).filter((h) => h && !NOISE.test(h));
    if (hs.length) withHandles++;
    for (const h of new Set(hs)) bump(h, 3);
  }
  // records with no handles: the commonest content words of their claims (a weaker signal, so counted once)
  for (const r of recs) {
    if (Array.isArray(r.o.handles) && r.o.handles.length) continue;
    const seen = new Set();
    for (const w of String(r.o.claim || '').toLowerCase().match(/[a-z][a-z0-9-]{3,}/g) || []) {
      if (STOP.has(w) || NOISE.test(w) || /^\d/.test(w) || seen.has(w)) continue;
      seen.add(w); bump(w);
    }
  }
  const rank = [...count.entries()].filter(([, c]) => c >= 2 || withHandles === 0 || recs.length === 1)
    .sort((a, b) => b[1] - a[1]); // stable: ties keep the order the words first appeared in
  const out = [];
  let size = 0;
  for (const [w] of rank) {
    const t = w.length > 28 ? w.slice(0, 27) + '…' : w;
    if (out.length >= limit || size + t.length > 90) continue;
    out.push(t); size += t.length + 2;
  }
  return out;
}

// ---- runs ----
export function runsOf(nums, prefix, width = 4) {
  const xs = [...new Set(nums)].sort((a, b) => a - b);
  const runs = [];
  for (const n of xs) {
    const last = runs[runs.length - 1];
    if (last && n === last[1] + 1) last[1] = n; else runs.push([n, n]);
  }
  const id = (n) => `${prefix}-${String(n).padStart(width, '0')}`;
  const parts = [];
  for (const [a, b] of runs) {
    if (a === b) parts.push(id(a));
    else if (b === a + 1) parts.push(`${id(a)}, ${id(b)}`);
    else parts.push(`${id(a)} to ${id(b)}`);
  }
  return parts.join(', ');
}

// ---- the generated block of INDEX.md ----
export function splitBoard(text) {
  const eol = /\r\n/.test(text) ? '\r\n' : '\n';
  const lines = text.split(/\r?\n/);
  const b = lines.findIndex((l) => BEGIN_RE.test(l));
  const e = lines.findIndex((l, i) => i > b && END_RE.test(l));
  if (b < 0 || e < 0) return null;
  return { eol, before: lines.slice(0, b), block: lines.slice(b, e + 1), after: lines.slice(e + 1) };
}

// The current records of sessions that the hand-written part names on no line (extractor records and closed proposals left out).
export function listedRecords(handWritten, journal) {
  const cur = currentOf(journal.records);
  const named = namedIn(handWritten);
  const closed = new Set();
  for (const r of cur) if (r.o.kind === 'adjudication') for (const s of Array.isArray(r.o.see) ? r.o.see : []) {
    const m = ID_RE.exec(String(s)); if (m) closed.add(canon(m[1], Number(m[2])));
  }
  const isClosedProposal = (r) => r.o.kind === 'open' && /^proposed correction of\b/i.test(String(r.o.claim || '')) && closed.has(r.id);
  return cur.filter((r) => !isExtractor(r.prefix) && !named.has(r.id) && !isClosedProposal(r));
}

// The block of INDEX.md: one line per kind (at most nine lines, however many writers there are), as id runs. The words
// and the journal file of each run are in JOURNAL-FILES.md (detailLines), so the board's length does not grow with the writers.
export function buildBlock(listed) {
  const out = [BEGIN];
  if (!listed.length) {
    out.push('Generated: every current record of a session is named by a line of this board or closed by an adjudication.');
  } else {
    out.push(`Generated: ${listed.length} current records of sessions that no other line of this board names, by kind, as id runs (the same by journal file, with words to search for: \`JOURNAL-FILES.md\`; one record: \`bash library/lookup.sh -f <id>\`):`);
    const firstFile = new Map();
    for (const r of listed) if (!firstFile.has(r.prefix) || r.file < firstFile.get(r.prefix)) firstFile.set(r.prefix, r.file);
    const writers = [...firstFile.keys()].sort((a, b) => (firstFile.get(a) < firstFile.get(b) ? -1 : firstFile.get(a) > firstFile.get(b) ? 1 : a < b ? -1 : 1));
    const kinds = new Set(listed.map((r) => r.o.kind));
    for (const kind of [...KIND_ORDER, ...[...kinds].filter((k) => !KIND_ORDER.includes(k)).sort()]) {
      const recs = listed.filter((r) => r.o.kind === kind);
      if (!recs.length) continue;
      const parts = writers.map((p) => recs.filter((r) => r.prefix === p)).filter((rs) => rs.length).map((rs) => runsOf(rs.map((r) => r.n), rs[0].prefix));
      out.push(`- ${kind} (${recs.length}): ${parts.join(', ')}`);
    }
  }
  out.push(END);
  return out;
}

// The same records by writer, journal file and kind, with words to search for: a section of JOURNAL-FILES.md.
export function detailLines(listed) {
  const out = [];
  const byWriter = new Map();
  for (const r of listed) {
    if (!byWriter.has(r.prefix)) byWriter.set(r.prefix, new Map());
    const files = byWriter.get(r.prefix);
    if (!files.has(r.file)) files.set(r.file, new Map());
    const kinds = files.get(r.file);
    if (!kinds.has(r.o.kind)) kinds.set(r.o.kind, []);
    kinds.get(r.o.kind).push(r);
  }
  const firstFile = (files) => [...files.keys()].sort()[0];
  const writers = [...byWriter.entries()].sort(([pa, fa], [pb, fb]) => (firstFile(fa) < firstFile(fb) ? -1 : firstFile(fa) > firstFile(fb) ? 1 : pa < pb ? -1 : 1));
  for (const [prefix, files] of writers) {
    const perFile = [];
    for (const file of [...files.keys()].sort()) {
      const kinds = files.get(file);
      const segs = [];
      for (const kind of [...KIND_ORDER, ...[...kinds.keys()].filter((k) => !KIND_ORDER.includes(k)).sort()]) {
        const recs = kinds.get(kind);
        if (!recs) continue;
        const words = topWords(recs, 5);
        segs.push(`${kind} ${runsOf(recs.map((r) => r.n), prefix)}${words.length ? ` (${words.join(', ')})` : ''}`);
      }
      const [date, stem] = file.split('/');
      perFile.push(`${date}${stem === prefix ? '' : '/' + stem} ${segs.join('; ')}`);
    }
    out.push(`- \`${prefix}\`: ${perFile.join(' / ')}`);
  }
  return out;
}


// ---- the directory file ----
function shortEvidence(p) {
  let s = String(p).replace(/#.*$/, '').replace(/^\.\//, '');
  if (s.startsWith(E_PREFIX)) s = 'E:' + s.slice(E_PREFIX.length);
  else if (s.startsWith(R_PREFIX)) s = 'R:' + s.slice(R_PREFIX.length);
  return s;
}

export function buildDirectory(journal, listed = []) {
  const cur = new Set(currentOf(journal.records).map((r) => r.id));
  const rows = [];
  for (const file of journal.files) {
    const recs = journal.records.filter((r) => r.file === file);
    const kinds = new Map();
    for (const r of recs) kinds.set(r.o.kind, (kinds.get(r.o.kind) || 0) + 1);
    const kindText = KIND_ORDER.filter((k) => kinds.has(k)).map((k) => `${kinds.get(k)} ${k}`).join(', ') || '-';
    const dates = recs.map((r) => String(r.o.date || '')).filter(Boolean).sort();
    const range = dates.length ? (dates[0] === dates[dates.length - 1] ? dates[0] : `${dates[0]} to ${dates[dates.length - 1]}`) : '-';
    const ev = new Map();
    for (const r of recs) for (const e of new Set((Array.isArray(r.o.evidence) ? r.o.evidence : []).map(shortEvidence).filter(Boolean))) ev.set(e, (ev.get(e) || 0) + 1);
    const src = [...ev.entries()].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1)).slice(0, 2).map(([e]) => `\`${e}\``).join(', ') || '-';
    const nCur = recs.filter((r) => cur.has(r.id)).length;
    const words = topWords(recs, 6).join(', ') || '-';
    rows.push(`| \`${file}.jsonl\` | ${recs.length}${nCur !== recs.length ? ` (${nCur} current)` : ''} | ${kindText} | ${range} | ${src} | ${words} |`);
  }
  const total = journal.records.length;
  return [
    '# Journal files (generated)',
    '',
    `Written by \`node tools/board.mjs\` from \`library/journal/*/*.jsonl\`; edit nothing here, the next run rewrites it. ${journal.files.length} files, ${total} records, ${cur.size} current (not superseded). The board (\`INDEX.md\`) names this file in its section "Journal files".`,
    '`E:` = `docs/program/evidence/harness-method-status-2026-11-18/`, `R:` = `docs/program/evidence/round3-2026-11-18/`. Records of the extractors (`x01` to `x48`, fill 1 and round 3) are found by word: `bash library/lookup.sh <word>`; read the place one cites before a decision rests on it (r57-0130).',
    '',
    '## Records of sessions that no line of the board names',
    '',
    listed.length
      ? 'By writer, journal file (date) and kind, as id runs with words to search for (the commonest handles of the records, or words of their claims where they have none). The board lists the same ids by kind.'
      : 'None: every current record of a session is named by a line of the board or closed by an adjudication.',
    '',
    ...detailLines(listed),
    '',
    '## Every journal file',
    '',
    '"Written from" is the evidence the file\'s records cite most; "search it for" are their commonest handles (or claim words where a record has no handles).',
    '',
    '| File | Records | Kinds | Dates | Written from | Search it for |',
    '|---|---|---|---|---|---|',
    ...rows,
    '',
  ];
}

// ---- build, update, check ----
const ROOT_DEFAULT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const paths = (root) => ({ index: join(root, 'library', 'INDEX.md'), dir: join(root, 'library', 'JOURNAL-FILES.md') });

export function buildBoard(root = ROOT_DEFAULT) {
  const p = paths(root);
  const indexText = readFileSync(p.index, 'utf8');
  const parts = splitBoard(indexText);
  if (!parts) throw new Error('library/INDEX.md has no generated block: add the two marker lines (tools/board.mjs, header) where the block belongs');
  const journal = readJournal(root);
  const handWritten = [...parts.before, ...parts.after].join('\n');
  const listed = listedRecords(handWritten, journal);
  const block = buildBlock(listed);
  const indexNew = [...parts.before, ...block, ...parts.after].join(parts.eol);
  const dirNew = buildDirectory(journal, listed).join('\n');
  const dirOld = existsSync(p.dir) ? readFileSync(p.dir, 'utf8') : null;
  const lines = indexNew.split(/\r?\n/).length - (/\r?\n$/.test(indexNew) ? 1 : 0);
  return { indexNew, dirNew, indexOld: indexText, dirOld, lines, bad: journal.bad, journal, block, listed };
}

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

export function updateBoard(root = ROOT_DEFAULT, tries = 4) {
  try {
    const b = buildBoard(root);
    const p = paths(root);
    const wrote = [];
    // another session may have edited INDEX.md while the journal was read: read it again, write only if it is unchanged
    if (b.indexNew !== b.indexOld) {
      if (readFileSync(p.index, 'utf8') !== b.indexOld) return tries > 1 ? updateBoard(root, tries - 1) : { ok: false, error: 'library/INDEX.md kept changing while the board was built; run again' };
      writeAtomic(p.index, b.indexNew); wrote.push('library/INDEX.md');
    }
    if (b.dirNew !== b.dirOld) { writeAtomic(p.dir, b.dirNew); wrote.push('library/JOURNAL-FILES.md'); }
    return { ok: true, wrote, lines: b.lines, bad: b.bad };
  } catch (e) {
    return { ok: false, error: String(e && e.message || e) };
  }
}

export function checkBoard(root = ROOT_DEFAULT, cap = CAP) {
  const problems = [];
  let b;
  try { b = buildBoard(root); } catch (e) { return { ok: false, problems: [String(e && e.message || e)], lines: 0 }; }
  if (b.indexNew !== b.indexOld) {
    const have = namedIn(b.indexOld);
    const miss = currentOf(b.journal.records).filter((r) => !isExtractor(r.prefix) && !have.has(r.id));
    problems.push(`the generated part of library/INDEX.md is stale${miss.length ? ` (${miss.length} current records of sessions are on no line of the board, for example ${miss.slice(0, 3).map((r) => r.id).join(', ')})` : ''}`);
  }
  if (b.dirNew !== b.dirOld) problems.push(`library/JOURNAL-FILES.md is ${b.dirOld === null ? 'missing' : 'stale'}`);
  if (b.lines > cap) problems.push(`library/INDEX.md has ${b.lines} lines, over its cap of ${cap} (README "The board")`);
  return { ok: problems.length === 0, problems, lines: b.lines, bad: b.bad };
}

// ---- command line ----
// True when this file is the program node was started on (not when another file imports it).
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
  const cap = Number(opt('--cap', CAP));
  const warn = (bad) => { if (bad && bad.length) console.error(`board: ${bad.length} journal line(s) not read (not a record): ${bad.slice(0, 3).join('; ')}${bad.length > 3 ? '; ...' : ''}`); };
  if (argv.includes('--check')) {
    const r = checkBoard(root, cap);
    warn(r.bad);
    if (r.ok) { console.log(`board: current (INDEX.md ${r.lines} lines, cap ${cap}).`); process.exit(0); }
    for (const p of r.problems) console.log(`board: ${p}.`);
    console.log('board: run `node tools/board.mjs` to rewrite the generated parts.');
    process.exit(1);
  } else if (argv.includes('--print')) {
    try { const b = buildBoard(root); console.log(b.block.join('\n')); console.log(''); console.log(b.dirNew); warn(b.bad); } catch (e) { console.error(`board: ${e.message}`); process.exit(2); }
  } else {
    const r = updateBoard(root);
    if (!r.ok) { console.error(`board: ${r.error}`); process.exit(2); }
    warn(r.bad);
    console.log(r.wrote.length ? `board: wrote ${r.wrote.join(' and ')} (INDEX.md ${r.lines} lines, cap ${cap}).` : `board: nothing to change (INDEX.md ${r.lines} lines, cap ${cap}).`);
    if (r.lines > cap) { console.log(`board: INDEX.md is over its cap of ${cap} lines.`); process.exit(1); }
  }
}

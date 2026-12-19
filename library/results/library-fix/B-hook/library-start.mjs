// Library start (version 1, 2026-12-04; version 0 was 2026-11-19). SessionStart hook: at every start, resume, clear and
// compaction of a session started in this repository, puts the library's look-up table and the next open task into the
// session's context and tells it to read the board first (r57-0009: open the record from the files, a compaction is no
// excuse). The text is cut from library/INDEX.md at each start, so it follows the board.
// Version 1 (library/AUDIT-2026-12-04.md, L04, L02, L10):
//  - The text is at most MAX characters. Version 0 cut it at 9,000 characters from the end, so the last table rows
//    and the NEXT task never arrived. Now the NEXT task is never cut (its own limit of 900 characters) and the whole
//    table is always carried: when the text would pass MAX, each row's "In short" cell is shortened (at a word, with
//    "…") to the longest length that fits, and only if even an empty cell does not fit is the text cut at the end.
//    The first two columns, what a session needs to find the record, are never shortened.
//  - One line tells a session that finishes work to add its results as records (README rule 4).
//  - Journal files that git does not track yet are named (records no other checkout can look up).
// On its own error it prints a one-line pointer instead.
import { readFileSync, appendFileSync, mkdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

export const MAX = 9000;
const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, '..', '..');

// Journal files in the working tree that git does not track: 'date/name.jsonl' paths; [] if none or if git cannot say.
export function untrackedJournal(root) {
  try {
    const r = spawnSync('git', ['-C', root, 'ls-files', '--others', '--exclude-standard', '--', 'library/journal'],
      { encoding: 'utf8', timeout: 3000, windowsHide: true, stdio: ['ignore', 'pipe', 'ignore'] });
    if (r.error || r.status !== 0) return [];
    return String(r.stdout).split(/\r?\n/).map((l) => l.trim()).filter((l) => /^library\/journal\/.+\.jsonl$/.test(l)).map((l) => l.slice('library/journal/'.length));
  } catch { return []; }
}

// s cut at a word at or below n characters, with an ellipsis.
const shorten = (s, n) => {
  if (s.length <= n) return s;
  const cut = s.slice(0, Math.max(1, n - 1));
  const sp = cut.lastIndexOf(' ');
  return (sp > n * 0.5 ? cut.slice(0, sp) : cut).replace(/[\s,;:(]+$/, '') + '…';
};

// The table's lines with the third cell ("In short") shortened to at most n characters.
function shortenRows(rows, n) {
  return rows.map((l) => {
    if (!/^\|/.test(l) || /^\|[-\s|]+\|?\s*$/.test(l)) return l;
    const cells = l.replace(/^\|\s?/, '').replace(/\s?\|\s*$/, '').split(/\s\|\s/);
    if (cells.length !== 3 || cells[2] === 'In short') return l;
    return `| ${cells[0]} | ${cells[1]} | ${n > 0 ? shorten(cells[2], n) : ''} |`;
  });
}

// The start text for a board (an array of lines), a source ('startup', 'compact', ...) and the journal files not tracked.
// Pure: the tests call it. Returns { text, cap } (cap: the "In short" length used, null if the table fitted as it is).
export function startText(board, source, untracked = [], max = MAX) {
  const at = (re) => board.findIndex((l) => re.test(l));
  const t0 = at(/^## Before you do this/), t1 = board.findIndex((l, i) => i > t0 && /^## /.test(l));
  const rows = t0 >= 0 ? board.slice(t0 + 1, t1 > t0 ? t1 : undefined) : ['(the look-up table was not found on the board)'];
  while (rows.length && !rows[rows.length - 1].trim()) rows.pop();
  const next = board.find((l) => /^\d+\.\s+NEXT\b/.test(l)) || '(no line marked NEXT on the board)';
  const head = source === 'compact'
    ? 'This session was just compacted. The summary is not the record: re-read library/INDEX.md now, and reopen from the files any record or document the work in hand rests on (r57-0009).'
    : 'Harness-engineering library: read library/INDEX.md (the board) before anything else, and again after any compaction (r57-0009).';
  const lines = [
    head,
    'Look a record up with Bash: `bash library/lookup.sh <id or word>` or `bash library/lookup.sh -f <id>` (the Grep tool drops the long lines). If the library has nothing, say "not recorded"; never answer from memory.',
    'Enforced by hooks here: helpers and child sessions name their kind and model (tier hook, r57-0150); no design questions to the owner (AskUserQuestion must start "approve:", "cap:" or "fact:", r57-0001); archived evidence is never edited and the journal is only appended to (record guard); a commit check refuses the same through shell writes.',
    'When you finish work, add its results as records (`node tools/journal.mjs`, library/README.md rule 4) before you hand back or end: a state file, report or hypothesis that no record names cannot be found through the library.',
  ];
  if (untracked.length) {
    const shown = untracked.slice(0, 6).join(', ') + (untracked.length > 6 ? ` and ${untracked.length - 6} more` : '');
    lines.push(`Journal files git does not track yet (their records cannot be looked up from another checkout): ${shown}. Commit what you wrote, by explicit paths; commit only your own files.`);
  }
  lines.push('', 'Before you do this, look this up (from the board):');
  const tail = ['', 'Next open task on the board: ' + shorten(next.replace(/^\d+\.\s+/, ''), 900)];
  const build = (tableRows, note) => [...lines, ...tableRows, ...(note ? [note] : []), ...tail].join('\n');
  let text = build(rows);
  let cap = null;
  if (text.length > max) {
    const note = (n) => `(The "In short" cells are ${n > 0 ? `shortened here to ${n} characters` : 'left out here'} to fit; the full table is on the board.)`;
    if (build(shortenRows(rows, 0), note(0)).length <= max) {
      let lo = 0, hi = Math.max(...rows.map((r) => r.length));
      while (lo < hi) { const mid = Math.ceil((lo + hi) / 2); if (build(shortenRows(rows, mid), note(mid)).length <= max) lo = mid; else hi = mid - 1; }
      cap = lo;
      text = build(shortenRows(rows, lo), note(lo));
    } else {
      // last resort, a table that does not fit with empty cells: the last rows go, never the NEXT task
      cap = 0;
      const keep = shortenRows(rows, 0);
      let left = 0;
      const out = () => `(To fit, the "In short" cells and the last ${left} rows of the table are left out here; the full table is on the board.)`;
      while (keep.length > 3 && build(keep, out()).length > max) { keep.pop(); left++; }
      text = build(keep, out());
    }
  }
  return { text, cap };
}

// Tests import this file for startText and set LIBRARY_START_AS_MODULE=1 first; a hook run by the app never has it.
if (process.env.LIBRARY_START_AS_MODULE !== '1') {
  let source = 'startup';
  try { const j = JSON.parse(readFileSync(0, 'utf8')); if (j && j.source) source = String(j.source); } catch {}
  let text, cap = null;
  try {
    const board = readFileSync(resolve(repo, 'library', 'INDEX.md'), 'utf8').split(/\r?\n/);
    ({ text, cap } = startText(board, source, untrackedJournal(repo)));
  } catch (e) {
    text = 'Harness-engineering library: read library/INDEX.md before anything else (the start hook could not read it: ' + String(e && e.message || e).slice(0, 120) + ').';
  }
  try {
    mkdirSync(resolve(here, '..', 'logs'), { recursive: true });
    appendFileSync(resolve(here, '..', 'logs', 'library-start.jsonl'), JSON.stringify({ t: Date.now(), source, chars: text.length, ...(cap !== null ? { cap } : {}) }) + '\n');
  } catch {}
  process.stdout.write(JSON.stringify({ hookSpecificOutput: { hookEventName: 'SessionStart', additionalContext: text } }));
  process.exit(0);
}

// tools/check-record.mjs: the record check (2026-12-04, library audit L02, session D). Run by tools/git-hooks/commit-msg
// with the message file as its argument (core.hooksPath = the absolute path of tools/git-hooks, so every worktree runs
// the main checkout's copy).
//
// Borrowed whole from the changelog-entry check (towncrier's `check`, the changesets bot): every change carries its
// entry or an explicit opt-out. Here a commit that adds a work-result document no current record names is refused,
// unless its message has a line
//     No record: <reason>
// Records staged in the same commit count: the records read are the journal files of the index being committed
// (HEAD's plus what is staged), not the working tree. Two kinds of commit pass at once:
//   - merge commits (MERGE_HEAD exists): what they bring in was checked where it was made;
//   - commits made outside the repository's main checkout (a linked worktree: the Rust move's landing worktrees under
//     C:/rust-work, tools/promote.mjs's worktree), so other worktrees' landing scripts are not disturbed.
// A repository whose index holds no journal file has no library to name a document, and passes.
//
// The rule is shared: this file exports what a work-result document is and what "a current record names it" means,
// and tools/library-coverage.mjs imports both, so the check and the measure cannot drift.
//
// What it cannot see: `git commit --no-verify`; a result written into an existing state file (only added files are
// looked at); whether a record holds a document's conclusion or only its name; documents an amended commit added
// before the amend; commits made by rebase, cherry-pick or revert without an editor (git runs no commit-msg hook then).
//
//   node tools/check-record.mjs <commit message file>     (CHECK_RECORD_SAY=1 prints the decision on stderr)
import { readFileSync } from 'node:fs';
import { basename, dirname, resolve } from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

// ---- the shared rule: what a work-result document is
// Outside the work: the library itself, archives, evidence, teaching material, build output.
export const OUT = /^(recovered|library|migration|node_modules|shots)\/|^docs\/program\/evidence\/|\/teaching\/|\/old\/|\/target\//;
// The kinds of file work ends in, by name.
export const KIND = /(STATE|REPORT|HANDBACK|HAND-BACK|RESULTS?|DONE|VERDICT|PLAN|DESIGN|HYPOTHESIS|JUDGE|SUMMARY|FINDINGS|CONCLUSION|DECISION|ARCH|RETRACTED|OWNER|PROPOSAL|NEXT|WHAT-IS-LEFT|START-HERE|ORCHESTRATION)[^/]*\.md$/i;
// Not work results: task briefs, working notes, folder guides.
export const NOT_RESULT = /\/briefs\/|\.notes\.md$|(^|\/)README\.md$/i;
// A repository path (forward slashes) that is a work-result document.
export const isWorkResult = (f) => f.endsWith('.md') && !OUT.test(f) && !NOT_RESULT.test(f) && KIND.test(basename(f));
// A byte-identical copy (a hand-over package, a kit copy) is one document: recorded if any copy is named.
export const docRecorded = (f, copies, recorded) => recorded(f) || copies.some((g) => recorded(g));

// ---- the shared rule: what "a current record names it" means
// The text a search sees, with the evidence shorthands written out.
export const expand = (s) => s.replace(/\bR:/g, 'docs/program/evidence/round3-2026-11-18/').replace(/\bE:/g, 'docs/program/evidence/harness-method-status-2026-11-18/');
// The lines of one journal file that can hold a record.
export const journalLines = (text) => text.split(/\r?\n/).filter((l) => l.trim());
// A journal file's place: library/journal/<day>/<writer>.jsonl.
export const JOURNAL_FILE = /^library\/journal\/[^/]+\/[^/]+\.jsonl$/;
// lines: every journal line; names: every file path of the repository (to know which file names are unique).
// recorded(path, after) = a current record (not superseded), dated on or after `after`, names the file: its path, its
// folder and name, or its name when no other file in the repository has that name. The search is case-insensitive over
// the whole record line, as `bash library/lookup.sh <name>` searches.
export function recordIndex(lines, names) {
  const recs = [];
  for (const l of lines) { try { recs.push({ r: JSON.parse(l), line: l }); } catch { /* not a record */ } }
  const ids = new Set(recs.map((x) => x.r.id));
  const superseded = new Set(recs.flatMap((x) => x.r.supersedes || []));
  const current = recs.filter((x) => !superseded.has(x.r.id));
  const hay = current.map((x) => expand(x.line).toLowerCase().replace(/\\\\/g, '/'));
  const dates = current.map((x) => x.r.date || '');
  const named = (needle, after = '') => { const n = needle.toLowerCase(); return hay.some((h, i) => dates[i] >= after && h.includes(n)); };
  const nameCount = new Map();
  for (const f of names) { const b = basename(f).toLowerCase(); nameCount.set(b, (nameCount.get(b) || 0) + 1); }
  function recorded(path, after = '') {
    const p = path.replace(/\\/g, '/');
    const b = basename(p);
    const two = basename(dirname(p)) + '/' + b;
    if (named(p, after) || named(two, after)) return true;
    return (nameCount.get(b.toLowerCase()) || 0) === 1 && named(b, after);
  }
  return { recs, ids, current, named, recorded };
}

// ---- the check
const NO_RECORD = /^[ \t]*No record:[ \t]*\S/im;
export const optedOut = (message) => NO_RECORD.test(message.split(/\r?\n/).filter((l) => !l.startsWith('#')).join('\n'));

function check(msgFile) {
  const say = process.env.CHECK_RECORD_SAY ? (s) => process.stderr.write(`check-record: ${s}\n`) : () => {};
  const git = (args, input) => execFileSync('git', ['-c', 'core.longpaths=true', ...args], { ...(input === undefined ? { encoding: 'utf8' } : { input }), maxBuffer: 1 << 28, stdio: ['pipe', 'pipe', 'pipe'] });
  const tryGit = (args) => { try { return git(args); } catch { return null; } };

  if (tryGit(['rev-parse', '-q', '--verify', 'MERGE_HEAD']) !== null) { say('a merge commit: passes.'); return 0; }
  const [gitDir, common] = git(['rev-parse', '--path-format=absolute', '--git-dir', '--git-common-dir']).trim().split(/\r?\n/);
  const norm = (p) => resolve(p).replace(/\\/g, '/').toLowerCase();
  if (norm(gitDir) !== norm(common)) { say('outside the main checkout: passes.'); return 0; }

  // What is staged: added work-result documents (renames are moves, not additions, as in the measure's git log).
  const added = git(['diff', '--cached', '--name-only', '--diff-filter=A', '-z']).split('\0').filter(Boolean).filter(isWorkResult);
  if (!added.length) { say('adds no work-result document: passes.'); return 0; }

  // The index being committed: every path with its blob, the journal among them.
  const entries = git(['ls-files', '-s', '-z']).split('\0').filter(Boolean).map((e) => {
    const tab = e.indexOf('\t'); const [, blob] = e.slice(0, tab).split(' '); return { path: e.slice(tab + 1), blob };
  });
  const journal = entries.filter((e) => JOURNAL_FILE.test(e.path));
  if (!journal.length) { say('no journal in this repository: passes.'); return 0; }
  const batch = git(['cat-file', '--batch'], journal.map((e) => e.blob).join('\n') + '\n');
  const lines = [];
  for (let at = 0; at < batch.length;) {
    const nl = batch.indexOf(10, at);
    const size = +batch.subarray(at, nl).toString('latin1').split(' ')[2];
    lines.push(...journalLines(batch.subarray(nl + 1, nl + 1 + size).toString('utf8')));
    at = nl + 1 + size + 1;
  }
  const untracked = git(['ls-files', '-z', '--others', '--exclude-standard']).split('\0').filter(Boolean);
  const { recorded } = recordIndex(lines, [...new Set(entries.map((e) => e.path))].concat(untracked));

  const blobOf = new Map(entries.map((e) => [e.path, e.blob]));
  const missing = added.filter((f) => {
    const b = basename(f).toLowerCase();
    const copies = entries.filter((e) => e.path !== f && basename(e.path).toLowerCase() === b && e.blob === blobOf.get(f)).map((e) => e.path);
    return !docRecorded(f, copies, recorded);
  });
  if (!missing.length) { say(`${added.length} work-result document(s), each named by a current record: passes.`); return 0; }
  if (optedOut(readFileSync(msgFile, 'utf8'))) { say(`${missing.length} unrecorded, with a "No record:" line: passes.`); return 0; }

  process.stderr.write([
    'check-record: this commit adds work-result documents that no current record names:',
    ...missing.map((f) => '  ' + f),
    'Write what each concluded as a record that names its path (node tools/journal.mjs, a dry run, then --append),',
    'stage the journal file and commit again. If there is nothing to record, add a line to the message:',
    '  No record: <reason>',
    '(library audit L02; the rule is shared with tools/library-coverage.mjs)',
    '',
  ].join('\n'));
  return 1;
}

const self = fileURLToPath(import.meta.url);
if (process.argv[1] && resolve(process.argv[1]).toLowerCase() === self.toLowerCase()) {
  if (!process.argv[2]) { process.stderr.write('usage: node tools/check-record.mjs <commit message file>\n'); process.exit(2); }
  process.exit(check(process.argv[2]));
}

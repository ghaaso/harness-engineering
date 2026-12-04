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
// and tools/library-coverage.mjs imports both, so the check and the measure cannot drift. tools/record-gaps.mjs uses
// the same two at the landing step and for its two lists (library audit 2, M02, M03, M14; round 2, R1).
//
// What it cannot see: `git commit --no-verify`; a result written into an existing state file (only added files are
// looked at; `node tools/record-gaps.mjs` lists documents changed after their newest naming record); whether a record
// holds a document's conclusion or only its name; documents an amended commit added before the amend; commits made by
// rebase, cherry-pick or revert without an editor (git runs no commit-msg hook then).
//
//   node tools/check-record.mjs <commit message file>     (CHECK_RECORD_SAY=1 prints the decision on stderr)
import { readFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

// A repository path with forward slashes and no leading ./
const slash = (p) => String(p).replace(/\\/g, '/').replace(/^(\.\/)+/, '');

// ---- the shared rule: what a work-result document is (by place and role, never by its name; audit 2, M02)
// Every markdown file the work adds is a work-result document, except in these places:
// Outside the work: the library itself, archives, evidence, teaching material, build output, installed packages.
export const OUT = /^(recovered|library|migration|shots)\/|(^|\/)node_modules\/|^docs\/program\/evidence\/|\/teaching\/|\/old\/|\/target\//;
// Not work results: task briefs, working notes (`.notes.md`), folder guides (README).
export const NOT_RESULT = /\/briefs\/|\.notes\.md$|(^|\/)README\.md$/i;
// Folders of working material (drafts, scratch, replays), declared in library/working-folders.txt: one folder a line,
// from the repository root, `#` starts a comment, a missing file means none. A document under one is not a result.
export const WORKING_FOLDERS = 'library/working-folders.txt';
// A hand-back folder (its name says it holds hand-backs: rust-handback, model-handback, hand-backs) counts whole: a
// working-folders line never takes it or a part of it out, nor does the working-note name. A unit's hand-back there
// is also recorded by a roll-up record for its level (see recordIndex).
export const HANDBACK_DIR = /(^|\/)[^/]*hand-?backs?\//i;
export const isHandback = (f) => HANDBACK_DIR.test(slash(f).replace(/[^/]*$/, ''));
// The old rule by name, kept only for readers that still import it (tools/library-coverage.mjs looks for byte-identical
// copies by it); it decides nothing here any more.
export const KIND = /(STATE|REPORT|HANDBACK|HAND-BACK|RESULTS?|DONE|VERDICT|PLAN|DESIGN|HYPOTHESIS|JUDGE|SUMMARY|FINDINGS|CONCLUSION|DECISION|ARCH|RETRACTED|OWNER|PROPOSAL|NEXT|WHAT-IS-LEFT|START-HERE|ORCHESTRATION)[^/]*\.md$/i;

// The folders of a working-folders file's text, as lower-case repository paths without a trailing slash.
export function parseWorkingFolders(text) {
  return String(text || '').split(/\r?\n/).map((l) => l.replace(/^\s*#.*$/, '').replace(/\s+#.*$/, '').trim())
    .filter(Boolean).map((l) => slash(l).replace(/\/+$/, '').toLowerCase()).filter(Boolean);
}
export function readWorkingFolders(root) {
  try { return parseWorkingFolders(readFileSync(join(root, WORKING_FOLDERS), 'utf8')); } catch { return []; }
}
// The rule with a given list of working folders.
export function makeIsWorkResult(folders = []) {
  const under = (f) => { const l = f.toLowerCase(); return folders.some((d) => l.startsWith(d + '/')); };
  return (path) => {
    const f = slash(path);
    if (!f.toLowerCase().endsWith('.md') || OUT.test(f)) return false;
    if (isHandback(f)) return !/(^|\/)README\.md$/i.test(f);
    return !NOT_RESULT.test(f) && !under(f);
  };
}
// The rule of this repository: its working-folders file is read once, at the first call.
const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
let defaultRule = null;
export const isWorkResult = (f) => (defaultRule ||= makeIsWorkResult(readWorkingFolders(ROOT)))(f);
// A byte-identical copy (a hand-over package, a kit copy) is one document: recorded if any copy is named.
export const docRecorded = (f, copies, recorded) => recorded(f) || copies.some((g) => recorded(g));

// ---- the shared rule: what "a current record names it" means
// The text a search sees, with the evidence shorthands written out.
export const expand = (s) => s.replace(/\bR:/g, 'docs/program/evidence/round3-2026-11-18/').replace(/\bE:/g, 'docs/program/evidence/harness-method-status-2026-11-18/');
// The lines of one journal file that can hold a record.
export const journalLines = (text) => text.split(/\r?\n/).filter((l) => l.trim());
// A journal file's place: library/journal/<day>/<writer>.jsonl.
export const JOURNAL_FILE = /^library\/journal\/[^/]+\/[^/]+\.jsonl$/;
// A name inside a record's text counts only as whole path segments (audit 2, M14): the character before it is not part
// of a file name (a slash is allowed: a longer path ending in it names it too), and the character after it neither
// continues the name nor opens a folder (`DESIGN-STATE.md` is not named by `KIT-DESIGN-STATE.md`, nor `X.md` by
// `X.md.bak` or `X.md/`). Text is compared in lower case.
const NAME_CHAR = /[a-z0-9_.-]/;
export function holdsName(hay, needle) {
  const n = needle.toLowerCase();
  if (!n) return false;
  for (let at = hay.indexOf(n); at >= 0; at = hay.indexOf(n, at + 1)) {
    const before = at ? hay[at - 1] : '';
    const after = hay[at + n.length] || '';
    if (before && NAME_CHAR.test(before)) continue;
    if (after && (/[a-z0-9_\-/]/.test(after) || (after === '.' && /[a-z0-9]/.test(hay[at + n.length + 1] || '')))) continue;
    return true;
  }
  return false;
}
// A roll-up name: a path whose last segment holds `*` (`research-tree/build/rust-handback/l2-*.md`), with at least one
// folder before it. It names the files of that folder whose name fits; it counts only for hand-backs (one roll-up
// record per stream and level, audit 2, M02 and M03).
const ROLLUP = /(?<![a-z0-9_.-])(?:\.\/)?((?:[a-z0-9_.-]+\/)+)([a-z0-9_.-]*\*[a-z0-9_.*-]*)/g;
const globName = (g) => new RegExp('^' + g.replace(/[.+^${}()|[\]\\]/g, '\\$&').replace(/\*/g, '[^/]*') + '$');

// lines: every journal line; names: every file path of the repository (to know which file names are unique).
// recorded(path, after) = a current record (not superseded), dated on or after `after`, names the file: its path, its
// folder and name, or its name when no other file in the repository has that name, each as whole path segments; a
// hand-back is also named by a roll-up name covering it. The search is case-insensitive over the whole record line,
// as `bash library/lookup.sh <name>` searches. newest(path) = the date of the newest current record naming it, or ''.
export function recordIndex(lines, names) {
  const recs = [];
  for (const l of lines) { try { recs.push({ r: JSON.parse(l), line: l }); } catch { /* not a record */ } }
  const ids = new Set(recs.map((x) => x.r.id));
  const superseded = new Set(recs.flatMap((x) => (Array.isArray(x.r.supersedes) ? x.r.supersedes : x.r.supersedes ? [x.r.supersedes] : [])));
  const current = recs.filter((x) => !superseded.has(x.r.id));
  const hay = current.map((x) => expand(x.line).toLowerCase().replace(/\\\\/g, '/'));
  const dates = current.map((x) => String(x.r.date || ''));
  // the indexes of the current records, dated on or after `after`, whose text holds `needle` as whole segments
  const namers = (needle, after = '') => { const n = needle.toLowerCase(); const out = []; hay.forEach((h, i) => { if (dates[i] >= after && h.includes(n) && holdsName(h, n)) out.push(i); }); return out; };
  const named = (needle, after = '') => namers(needle, after).length > 0;
  const rollups = [];
  hay.forEach((h, i) => { for (const m of h.matchAll(ROLLUP)) rollups.push({ dir: m[1].replace(/\/+$/, ''), name: globName(m[2]), i }); });
  const nameCount = new Map();
  for (const f of names) { const b = basename(f).toLowerCase(); nameCount.set(b, (nameCount.get(b) || 0) + 1); }
  function whoNames(path, after = '') {
    const p = slash(path);
    const b = basename(p);
    const two = basename(dirname(p)) + '/' + b;
    const found = new Set([...namers(p, after), ...namers(two, after)]);
    if ((nameCount.get(b.toLowerCase()) || 0) === 1) for (const i of namers(b, after)) found.add(i);
    if (isHandback(p)) {
      const dir = dirname(p).toLowerCase(), lb = b.toLowerCase();
      for (const r of rollups) if (dates[r.i] >= after && (dir === r.dir || dir.endsWith('/' + r.dir) || r.dir.endsWith('/' + dir)) && r.name.test(lb)) found.add(r.i);
    }
    return [...found];
  }
  const recorded = (path, after = '') => whoNames(path, after).length > 0;
  const newest = (path) => whoNames(path).reduce((m, i) => (dates[i] > m ? dates[i] : m), '');
  return { recs, ids, current, named, recorded, whoNames, newest };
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
  // The working folders are those of this checkout's library/working-folders.txt as it stands on disk.
  const rule = makeIsWorkResult(readWorkingFolders(git(['rev-parse', '--show-toplevel']).trim()));
  const added = git(['diff', '--cached', '--name-only', '--diff-filter=A', '-z']).split('\0').filter(Boolean).filter(rule);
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
    'stage the journal file and commit again. A unit\'s hand-back is also named by a roll-up record of its level',
    '(a path such as research-tree/build/rust-handback/l2-*.md). Working material (drafts, scratch) is not a result:',
    'list its folder in library/working-folders.txt. If there is nothing to record, add a line to the message:',
    '  No record: <reason>',
    '(library audits L02 and M02; the rule is shared with tools/library-coverage.mjs and tools/record-gaps.mjs)',
    '',
  ].join('\n'));
  return 1;
}

const self = fileURLToPath(import.meta.url);
if (process.argv[1] && resolve(process.argv[1]).toLowerCase() === self.toLowerCase()) {
  if (!process.argv[2]) { process.stderr.write('usage: node tools/check-record.mjs <commit message file>\n'); process.exit(2); }
  process.exit(check(process.argv[2]));
}

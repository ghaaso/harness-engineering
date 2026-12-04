// tools/record-gaps.mjs: where finished work has no record in the library (library audit 2, M03; round 2, R1,
// 2026-12-04). Read-only: it reports, it never refuses or writes.
//
//   node tools/record-gaps.mjs [--repo DIR] [--since 2026-11-18] [--json]
//       the two lists: (1) commits whose message used "No record: <reason>", with the reason; (2) work-result documents
//       changed after the newest current record that names them (a result written into a state file after its record).
//   node tools/record-gaps.mjs landing <unit> [--repo DIR] [--merge COMMIT] [--json]
//       the record check at the landing step: the unit's hand-backs, and those no current record names. Run by
//       research-tree/tools/land.mjs after a unit lands (its line gets `handbacks` and `unrecorded`).
//
// What a work-result document is and what "a current record names it" means come from tools/check-record.mjs (the
// commit check and tools/library-coverage.mjs use the same), so the three cannot drift. A unit's hand-back is also
// named by a roll-up record of its level: a record holding a path such as research-tree/build/rust-handback/l2-*.md.
//
// A unit's hand-backs, by place: (a) in a hand-back folder (rust-handback, model-handback), a markdown file named
// <unit>.md or <unit>-<anything>.md (fp-B6.md, mb-GMODEL-NOTES.md); (b) the markdown files of a folder <unit> inside a
// folder named units (research-tree/build/units/PA2/report.md); (c) with --merge, the work-result documents the merge
// adds against its first parent. The records read are the journal on disk in DIR (committed or not) and, with --merge,
// the journal of the merge's tree.
//
// What it cannot see: a hand-back written somewhere else, or under another name; whether a record holds what the
// hand-back concluded or only its name; day boundaries (git's short date is the author's local day, a record's date
// is the day its writer wrote); documents changed before --since; when a document was written, where a later bulk
// commit carried it (list 2 then dates it the commit's day).
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, basename, dirname, resolve } from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { makeIsWorkResult, readWorkingFolders, recordIndex, journalLines, JOURNAL_FILE } from './check-record.mjs';

const gitIn = (root) => (args, input) => execFileSync('git', ['-c', 'core.longpaths=true', '-C', root, ...args],
  { ...(input === undefined ? { encoding: 'utf8' } : { input }), maxBuffer: 1 << 28, stdio: ['pipe', 'pipe', 'pipe'] });

// Every file path of the checkout (tracked and untracked, ignored files left out).
export function repoNames(root) {
  const git = gitIn(root);
  const tracked = git(['ls-files', '-z']).split('\0').filter(Boolean);
  const untracked = git(['ls-files', '-z', '--others', '--exclude-standard']).split('\0').filter(Boolean);
  return { tracked, untracked, all: [...new Set(tracked.concat(untracked))] };
}

// The journal lines on disk in root (library/journal/<day>/<writer>.jsonl), and with `commit` those of its tree.
export function journalOf(root, commit) {
  const lines = new Set();
  const jdir = join(root, 'library', 'journal');
  let days = [];
  try { days = readdirSync(jdir); } catch { /* no library */ }
  for (const d of days) {
    const p = join(jdir, d);
    try { if (!statSync(p).isDirectory()) continue; } catch { continue; }
    for (const f of readdirSync(p)) if (f.endsWith('.jsonl')) for (const l of journalLines(readFileSync(join(p, f), 'utf8'))) lines.add(l);
  }
  if (commit) {
    const git = gitIn(root);
    const entries = git(['ls-tree', '-r', '-z', commit, '--', 'library/journal']).split('\0').filter(Boolean)
      .map((e) => { const tab = e.indexOf('\t'); return { path: e.slice(tab + 1), blob: e.slice(0, tab).split(' ')[2] }; })
      .filter((e) => JOURNAL_FILE.test(e.path));
    if (entries.length) {
      const batch = git(['cat-file', '--batch'], entries.map((e) => e.blob).join('\n') + '\n');
      for (let at = 0; at < batch.length;) {
        const nl = batch.indexOf(10, at);
        const size = +batch.subarray(at, nl).toString('latin1').split(' ')[2];
        for (const l of journalLines(batch.subarray(nl + 1, nl + 1 + size).toString('utf8'))) lines.add(l);
        at = nl + 1 + size + 1;
      }
    }
  }
  return [...lines];
}

const HANDBACK_FOLDER = /(^|\/)[^/]*hand-?backs?$/i;
// The unit's hand-back documents among `names` (see the header), each a work-result document by `rule`.
export function handbacksOf(unit, names, rule, added = []) {
  const u = unit.toLowerCase();
  const inUnits = new RegExp('(^|/)units/' + u.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '/');
  const out = new Set();
  for (const f of names) {
    const l = f.toLowerCase(), b = basename(l);
    const own = HANDBACK_FOLDER.test(dirname(l)) && (b === u + '.md' || b.startsWith(u + '-'));
    if ((own || inUnits.test(l)) && rule(f)) out.add(f);
  }
  for (const f of added) if (rule(f)) out.add(f);
  return [...out].sort();
}

// The record check at the landing step: { unit, handbacks, unrecorded }.
export function landingGaps(root, unit, merge) {
  const git = gitIn(root);
  const { all } = repoNames(root);
  const rule = makeIsWorkResult(readWorkingFolders(root));
  const added = merge ? git(['diff', '--name-only', '-z', '--diff-filter=A', `${merge}^1`, merge]).split('\0').filter(Boolean) : [];
  const handbacks = handbacksOf(unit, all, rule, added);
  const { recorded } = recordIndex(journalOf(root, merge), all.concat(added));
  return { unit, merge: merge || null, handbacks, unrecorded: handbacks.filter((f) => !recorded(f)) };
}

// List 1: commits since `since` whose message has "No record: <reason>" (comment lines left out), with the reason.
const NO_RECORD_LINE = /^[ \t]*No record:[ \t]*(\S.*?)\s*$/i;
export function noRecordCommits(root, since) {
  const raw = gitIn(root)(['log', `--since=${since}`, '--date=short', '--format=%x01%h%x02%ad%x02%s%x02%B']);
  const out = [];
  for (const c of raw.split('\x01').filter(Boolean)) {
    const [commit, day, subject, body = ''] = c.split('\x02');
    const reasons = body.split(/\r?\n/).filter((l) => !l.startsWith('#')).map((l) => NO_RECORD_LINE.exec(l)).filter(Boolean).map((m) => m[1]);
    if (reasons.length) out.push({ commit, day, subject: subject.trim(), reason: reasons.join(' | ') });
  }
  return out;
}

// List 2: work-result documents whose last change (the newest commit since `since`, or the day on disk when changed
// and not committed) is later than the newest current record naming them. Documents no record names are not here.
export function changedAfterRecord(root, since, idx = null, names = null) {
  const git = gitIn(root);
  if (!names) { names = repoNames(root); names.set = new Set(names.all); }
  if (!idx) idx = recordIndex(journalOf(root), names.all);
  const rule = makeIsWorkResult(readWorkingFolders(root));
  const last = new Map(); // path -> newest day of a commit changing it (git log is newest first)
  const log = git(['log', `--since=${since}`, '--no-merges', '--date=short', '--name-only', '--format=%x01%ad']);
  for (const block of log.split('\x01').filter(Boolean)) {
    const [day, ...fs] = block.split(/\r?\n/).filter(Boolean);
    for (const f of fs) if (!last.has(f)) last.set(f, day);
  }
  const dayOnDisk = (f) => { try { return new Date(statSync(join(root, f)).mtimeMs).toISOString().slice(0, 10); } catch { return ''; } };
  const changedNow = git(['diff', '--name-only', '-z', 'HEAD']).split('\0').filter(Boolean).concat(names.untracked);
  for (const f of changedNow) { const d = dayOnDisk(f); if (d && d > (last.get(f) || '')) last.set(f, d); }
  const ids = (path, day) => idx.whoNames(path).map((i) => idx.current[i].r).filter((r) => String(r.date || '') === day).map((r) => r.id);
  const out = [];
  for (const [f, day] of last) {
    if (day < since || !rule(f) || !names.set.has(f)) continue;
    const newest = idx.newest(f);
    if (newest && day > newest) out.push({ path: f, changed: day, newest_record: newest, ids: ids(f, newest) });
  }
  return out.sort((a, b) => (a.newest_record < b.newest_record ? -1 : a.newest_record > b.newest_record ? 1 : a.path < b.path ? -1 : 1));
}

function main(argv) {
  const opt = (n, d) => { const i = argv.indexOf(n); return i >= 0 && argv[i + 1] && !argv[i + 1].startsWith('--') ? argv[i + 1] : d; };
  const json = argv.includes('--json');
  const root = resolve(opt('--repo', execFileSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim()));
  const write = (s) => process.stdout.write(s + '\n');
  if (argv[0] === 'landing') {
    const unit = argv[1];
    if (!unit || unit.startsWith('--') || !/^[A-Za-z0-9][A-Za-z0-9._-]{0,79}$/.test(unit)) { process.stderr.write('usage: node tools/record-gaps.mjs landing <unit> [--repo DIR] [--merge COMMIT] [--json]\n'); return 64; }
    const r = landingGaps(root, unit, opt('--merge'));
    if (json) { write(JSON.stringify(r)); return 0; }
    if (!r.handbacks.length) write(`record-gaps: no hand-back of ${unit} found (a hand-back folder's ${unit}.md or ${unit}-*.md, units/${unit}/)`);
    else write(`record-gaps: ${unit}: ${r.handbacks.length} hand-back(s), ${r.unrecorded.length} named by no current record`);
    for (const f of r.unrecorded) write('  ' + f);
    if (r.unrecorded.length) write('Write what each concluded as a record naming its path (node tools/journal.mjs), or one roll-up record for the level (a path such as <folder>/<level>-*.md).');
    return 0;
  }
  if (argv[0] && !argv[0].startsWith('--')) { process.stderr.write('usage: node tools/record-gaps.mjs [landing <unit>] [--repo DIR] [--since DAY] [--merge COMMIT] [--json]\n'); return 64; }
  const since = opt('--since', '2026-11-18');
  const names = repoNames(root);
  names.set = new Set(names.all);
  const idx = recordIndex(journalOf(root), names.all);
  const r = { since, no_record: noRecordCommits(root, since), changed_after_record: changedAfterRecord(root, since, idx, names) };
  if (json) { write(JSON.stringify(r)); return 0; }
  write(`Since ${since}.`);
  write(`1. Commits with "No record:": ${r.no_record.length}`);
  for (const c of r.no_record) write(`  ${c.commit} ${c.day} ${c.subject}\n      No record: ${c.reason}`);
  write(`2. Work-result documents changed after their newest naming record: ${r.changed_after_record.length}`);
  for (const d of r.changed_after_record) write(`  ${d.path}  changed ${d.changed}, newest record ${d.newest_record} (${d.ids.join(', ')})`);
  return 0;
}

const self = fileURLToPath(import.meta.url);
if (process.argv[1] && resolve(process.argv[1]).toLowerCase() === self.toLowerCase()) process.exit(main(process.argv.slice(2)));

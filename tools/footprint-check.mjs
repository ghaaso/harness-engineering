// tools/footprint-check.mjs: which records may be out of date because the files they rest on changed (audit L13,
// library/README.md field `footprint`). Read-only.
//
//   node tools/footprint-check.mjs [--json out.json] [--all] [--evidence]
//
// 1. Footprint. A current record (no record names it in `supersedes`) that has a `footprint` is listed when a file of its
//    footprint (a file, or any file under a folder) was last changed on a day later than the record's `date`. "Changed"
//    is the day of the file's last git commit, or today when the file has uncommitted changes. A footprint path that is
//    not a file or folder of this repository is listed as "not found" (a bare path of an extractor record such as
//    `notes/r3-changes.md` is relative to another folder and is not guessed).
//    A listed record is DOUBTFUL, not wrong: the README says a record goes stale by a change to its footprint, and this
//    check only says which records to read again. By day, not by hour: a change on the record's own day is not listed.
//    Records written by readers from documents (the prefixes of library/reader-prefixes.txt: x, lc, lb, ld) are left
//    out unless --all.
// 2. --evidence: the evidence paths of current records that name a file that does not exist (a path in this repository,
//    its `#` section cut, `E:` and `R:` expanded; URLs, commit ids and paths outside the repository are not looked at).
// Exit code 0 always: this is a report, not a gate. What it cannot see: a change that does not matter to the record; a
// record whose footprint is missing (306 of the 4,000 or so records have one); a file renamed (git log by path stops).
import { readFileSync, readdirSync, statSync, existsSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { execFileSync } from 'node:child_process';
import { journalLines, expand } from './check-record.mjs';

const argv = process.argv.slice(2);
const opt = (n, d) => { const i = argv.indexOf(n); return i >= 0 ? argv[i + 1] : d; };
const withX = argv.includes('--all');
const top = execFileSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim();
const git = (...a) => execFileSync('git', ['-c', 'core.longpaths=true', '-C', top, ...a], { encoding: 'utf8', maxBuffer: 1 << 28 });

// ---- current records
const jdir = join(top, 'library', 'journal');
const recs = [];
for (const d of readdirSync(jdir)) {
  const p = join(jdir, d);
  if (!statSync(p).isDirectory()) continue;
  for (const f of readdirSync(p)) if (f.endsWith('.jsonl')) for (const l of journalLines(readFileSync(join(p, f), 'utf8'))) { try { recs.push(JSON.parse(l)); } catch { /* not a record */ } }
}
// Records written by readers from documents: the id's prefix (the part before the last "-") matches a line of
// library/reader-prefixes.txt (the one list; lookup, the board and the coverage measure read the same file).
const readerPatterns = (() => {
  try { return readFileSync(join(top, 'library', 'reader-prefixes.txt'), 'utf8').split(/\r?\n/).map((l) => l.trim()).filter((l) => l && !l.startsWith('#')); } catch { return []; }
})();
const readerRe = readerPatterns.length ? new RegExp('^(' + readerPatterns.join('|') + ')$') : null;
const isReader = (id) => !!readerRe && readerRe.test(String(id).replace(/-[^-]*$/, ''));
const superseded = new Set(recs.flatMap((r) => (Array.isArray(r.supersedes) ? r.supersedes : r.supersedes ? [r.supersedes] : [])));
const current = recs.filter((r) => !superseded.has(r.id) && (withX || !isReader(r.id)));

// ---- the day each file was last changed: one pass over git's history, newest first (the first day seen is the last change)
const lastDay = new Map();
const log = git('log', '--no-merges', '--name-only', '--date=short', '--format=%x01%ad');
for (const block of log.split('\x01').filter(Boolean)) {
  const [day, ...fs] = block.split(/\r?\n/).filter(Boolean);
  for (const f of fs) if (!lastDay.has(f)) lastDay.set(f, day);
}
const today = new Date().toISOString().slice(0, 10);
for (const l of git('status', '--porcelain', '-z', '--untracked-files=no').split('\0').filter(Boolean)) lastDay.set(l.slice(3).replace(/\\/g, '/'), today);
const files = [...lastDay.keys()];
const changedDay = (path) => {
  const p = path.replace(/\\/g, '/').replace(/\/+$/, '');
  if (lastDay.has(p)) return { day: lastDay.get(p), file: p };
  let best = null;
  for (const f of files) if (f.startsWith(p + '/') && (!best || lastDay.get(f) > best.day)) best = { day: lastDay.get(f), file: f };
  return best;
};
const exists = (p) => { try { return existsSync(join(top, p)); } catch { return false; } };

// ---- 1. footprints
const withFp = current.filter((r) => Array.isArray(r.footprint) && r.footprint.length);
const doubtful = [], notFound = [];
for (const r of withFp) {
  const changed = [];
  let byFile = false; // a file the record names itself changed, not only a file inside a folder it names
  for (const fp of r.footprint) {
    const c = changedDay(fp);
    if (c && c.day > (r.date || '')) {
      const inFolder = c.file !== fp.replace(/\/+$/, '');
      if (!inFolder) byFile = true;
      changed.push(`${fp}${inFolder ? ' (' + c.file + ')' : ''} ${c.day}`);
    }
    else if (!c && !exists(fp.replace(/\/+$/, ''))) notFound.push({ id: r.id, path: fp });
  }
  if (changed.length) doubtful.push({ id: r.id, kind: r.kind, date: r.date, byFile, changed });
}
doubtful.sort((a, b) => (a.date < b.date ? 1 : a.date > b.date ? -1 : a.id < b.id ? -1 : 1));
console.log(`Footprints: ${withFp.length} current records${withX ? '' : ' of sessions'} have one (${current.length} current in all).`);
const nFile = doubtful.filter((d) => d.byFile).length;
console.log(`Doubtful (a footprint file changed on a day after the record's date): ${doubtful.length}; ${nFile} because a file the record names changed, ${doubtful.length - nFile} only because a file inside a folder it names changed.`);
for (const d of doubtful.slice(0, 40)) console.log(`  ${d.id} (${d.date}, ${d.kind}): ${d.changed.slice(0, 3).join('; ')}${d.changed.length > 3 ? ` and ${d.changed.length - 3} more` : ''}`);
if (doubtful.length > 40) console.log(`  ... ${doubtful.length - 40} more (use --json)`);
console.log(`Footprint paths that are not in this repository: ${notFound.length}${notFound.length ? ' (e.g. ' + notFound.slice(0, 3).map((n) => `${n.id} ${n.path}`).join('; ') + ')' : ''}.`);

// ---- 2. evidence paths that point at missing files
let missingEvidence = null;
if (argv.includes('--evidence')) {
  missingEvidence = [];
  let total = 0;
  for (const r of current) {
    for (const e of r.evidence || []) {
      const raw = expand(String(e)).split('#')[0].trim().split(/[,;\s]/)[0].replace(/\\/g, '/'); // the path, not the prose after it
      if (!raw || /^[a-z]+:\/\//i.test(raw) || /^[0-9a-f]{7,40}$/.test(raw) || /^[A-Za-z]:\//.test(raw) || /^\.\.\//.test(raw) || /[*?()]/.test(raw) || !/[./]/.test(raw)) continue;
      total++;
      if (!exists(raw) && !exists(raw.replace(/\/+$/, ''))) missingEvidence.push({ id: r.id, path: raw });
    }
  }
  console.log(`Evidence paths checked: ${total}; naming a file that is not there: ${missingEvidence.length}.`);
  for (const m of missingEvidence.slice(0, 30)) console.log(`  ${m.id}: ${m.path}`);
  if (missingEvidence.length > 30) console.log(`  ... ${missingEvidence.length - 30} more (use --json)`);
}
const out = opt('--json');
if (out) writeFileSync(out, JSON.stringify({ measured: new Date().toISOString(), withFootprint: withFp.length, current: current.length, doubtful, notFound, missingEvidence }, null, 1));

// tools/library-coverage.mjs: how much of the work done in this repository the record library holds.
// Read-only. Written 2026-12-04 for the owner's report that the library covers about 10 % of the work.
//
//   node tools/library-coverage.mjs [--since 2026-11-18] [--json out.json] [--list missing.txt]
//
// Three measures, each a share with its count:
//  1. Work documents: the documents work ends in (state files, reports, hand-backs, hypotheses, designs, plans,
//     verdicts, results), added since the library began (git, plus untracked ones on disk with a later date).
//     Recorded = a current record (not superseded) names the file: its path, its folder and name, or its name when
//     no other file in the repository has that name. The same test is what `bash library/lookup.sh <name>` does
//     (a case-insensitive search of every current record's line), so "recorded" also means "lookup finds it".
//  2. Commits since the library began (no merges): linked = the message names a record id that exists, the commit
//     adds journal lines, or a file it changed is named by a current record (journal and generic files excepted).
//  3. The board: current records of sessions (not the extractors' x records) whose id is on library/INDEX.md, alone
//     or inside a run "a-0001 to a-0009" / "a-0001 to 0009".
// What it cannot see: whether a record says everything a document concluded; work that left no file or commit.
// What a work-result document is and what "a current record names it" means are shared with the commit check
// (tools/check-record.mjs, run by tools/git-hooks/commit-msg), so the check and this measure cannot drift.
import { readFileSync, readdirSync, statSync, existsSync, writeFileSync } from 'node:fs';
import { join, basename } from 'node:path';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { OUT, KIND, isWorkResult, docRecorded, journalLines, recordIndex } from './check-record.mjs';

const argv = process.argv.slice(2);
const opt = (n, d) => { const i = argv.indexOf(n); return i >= 0 ? argv[i + 1] : d; };
const since = opt('--since', '2026-11-18');
const top = execFileSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim();
const git = (...a) => execFileSync('git', ['-c', 'core.longpaths=true', '-C', top, ...a], { encoding: 'utf8', maxBuffer: 1 << 28 });

// ---- the journal
const jdir = join(top, 'library', 'journal');
const lines = [];
for (const d of readdirSync(jdir)) {
  const p = join(jdir, d);
  if (!statSync(p).isDirectory()) continue;
  for (const f of readdirSync(p)) if (f.endsWith('.jsonl')) lines.push(...journalLines(readFileSync(join(p, f), 'utf8')));
}
// ---- every file name in the repository, to know which names are unique; the records and the test "a current
// record names it" (shared with the commit check)
const tracked = git('ls-files', '-z').split('\0').filter(Boolean);
const untracked = git('ls-files', '-z', '--others', '--exclude-standard').split('\0').filter(Boolean);
const { recs, ids, current, recorded } = recordIndex(lines, [...tracked, ...untracked]);

// ---- 1. work documents (what a work-result document is: shared with the commit check)
const addedLog = git('log', `--since=${since}`, '--no-merges', '--diff-filter=A', '--name-only', '--date=short', '--format=%x01%ad');
const added = new Map(); // file -> day it was first added (log is newest first, so the last seen is the first add)
for (const block of addedLog.split('\x01').filter(Boolean)) {
  const [day, ...fs] = block.split(/\r?\n/).filter(Boolean);
  for (const f of fs) added.set(f, day);
}
const sinceMs = Date.parse(since + 'T00:00:00Z');
for (const f of untracked) {
  try { const m = statSync(join(top, f)).mtimeMs; if (m >= sinceMs && !added.has(f)) added.set(f, new Date(m).toISOString().slice(0, 10)); } catch { /* gone */ }
}
// Not work results: task briefs, working notes, folder guides. A byte-identical copy (a hand-over package, a kit copy)
// is one document: counted once, recorded if any copy is named.
const docs = [...added.keys()].filter((f) => isWorkResult(f) && existsSync(join(top, f))).sort();
const hashOf = (f) => createHash('sha256').update(readFileSync(join(top, f))).digest('hex');
const sameName = new Map();
for (const f of tracked.concat(untracked)) { const b = basename(f).toLowerCase(); if (KIND.test(b)) (sameName.get(b) || sameName.set(b, []).get(b)).push(f); }
const seen = new Map(); // hash -> row
const docRows = [];
for (const f of docs) {
  const h = hashOf(f);
  const copies = (sameName.get(basename(f).toLowerCase()) || []).filter((g) => g !== f && existsSync(join(top, g)) && hashOf(g) === h);
  const ok = docRecorded(f, copies, recorded);
  if (seen.has(h)) { const row = seen.get(h); row.ok = row.ok || ok; row.copies.push(f); continue; }
  const row = { f, day: added.get(f), ok, copies: [] };
  seen.set(h, row); docRows.push(row);
}
const docOk = docRows.filter((x) => x.ok).length;

// ---- 2. commits
const SKIP = /^library\/journal\/|(^|\/)(README|INDEX|STATE|CLAUDE|DONE|NOTES|BRIEF)\.md$|\.json$|\.lock$|\.(png|jpg|svg)$/i;
const raw = git('log', `--since=${since}`, '--no-merges', '--name-only', '--date=short', '--format=%x01%h %ad%x02%s%n%b%x03');
const commits = raw.split('\x01').filter(Boolean).map((c) => {
  const [hd, rest] = c.split('\x02');
  const [h, day] = hd.split(' ');
  const [msg, files] = rest.split('\x03');
  return { h, day, subj: msg.split(/\r?\n/)[0], msg, files: (files || '').split(/\r?\n/).filter(Boolean) };
});
let byId = 0, byJournal = 0, byFile = 0;
const commitRows = commits.map((c) => {
  const idsIn = (c.msg.match(/\b[a-z][a-z0-9]*-\d{4,}\b/g) || []).filter((i) => ids.has(i)); // ids: four digits or more (numbering v2)
  if (idsIn.length) { byId++; return { ...c, ok: true }; }
  if (c.files.some((f) => /^library\/journal\/.*\.jsonl$/.test(f))) { byJournal++; return { ...c, ok: true }; }
  if (c.files.some((f) => !SKIP.test(f) && !OUT.test(f) && recorded(f, c.day))) { byFile++; return { ...c, ok: true }; }
  return { ...c, ok: false };
});
const comOk = commitRows.filter((x) => x.ok).length;

// ---- 3. the board
const board = readFileSync(join(top, 'library', 'INDEX.md'), 'utf8');
const onBoard = new Set(board.match(/\b[a-z][a-z0-9]*-\d{4,}\b/g) || []);
for (const m of board.matchAll(/\b([a-z][a-z0-9]*)-(\d{4,}) to (?:\1-)?(\d{4,})\b/g)) {
  for (let n = +m[2]; n <= +m[3]; n++) onBoard.add(`${m[1]}-${String(n).padStart(4, '0')}`);
}
const sessionCur = current.filter((x) => !/^x\d+-/.test(x.r.id));
const boardRows = sessionCur.map((x) => ({ id: x.r.id, date: x.r.date, ok: onBoard.has(x.r.id) }));
const boardOk = boardRows.filter((x) => x.ok).length;

const pct = (a, b) => (b ? Math.round((1000 * a) / b) / 10 : 0);
const result = {
  measured: new Date().toISOString(), since,
  records: { all: recs.length, current: current.length, sessionCurrent: sessionCur.length },
  documents: { total: docRows.length, recorded: docOk, pct: pct(docOk, docRows.length) },
  commits: { total: commitRows.length, linked: comOk, pct: pct(comOk, commitRows.length), byId, byJournal, byFile },
  board: { sessionRecords: boardRows.length, onBoard: boardOk, pct: pct(boardOk, boardRows.length) },
};
console.log(`Since ${since}. Records: ${recs.length}, current ${current.length}, of sessions ${sessionCur.length}.`);
console.log(`1. Work documents recorded: ${docOk} of ${docRows.length} (${result.documents.pct} %)`);
console.log(`2. Commits linked to a record: ${comOk} of ${commitRows.length} (${result.commits.pct} %): by id ${byId}, adds records ${byJournal}, by file ${byFile}`);
console.log(`3. Session records on the board: ${boardOk} of ${boardRows.length} (${result.board.pct} %)`);
// The same three, split at a day (default 2026-11-25, the day after the board's last rebuild by hand).
const split = opt('--split', '2026-11-25');
const part = (rows, key, test) => { const r = rows.filter(test); const ok = r.filter((x) => x.ok).length; return { total: r.length, ok, pct: pct(ok, r.length) }; };
result.split = { day: split };
for (const [name, rows, key] of [['documents', docRows, 'day'], ['commits', commitRows, 'day'], ['board', boardRows, 'date']]) {
  result.split[name] = { before: part(rows, key, (x) => (x[key] || '') < split), from: part(rows, key, (x) => (x[key] || '') >= split) };
  const s = result.split[name];
  console.log(`   ${name}: before ${split} ${s.before.ok} of ${s.before.total} (${s.before.pct} %); from ${split} ${s.from.ok} of ${s.from.total} (${s.from.pct} %)`);
}
const jsonOut = opt('--json');
if (jsonOut) writeFileSync(jsonOut, JSON.stringify({ ...result, docRows, commitRows: commitRows.map(({ h, day, subj, ok }) => ({ h, day, subj, ok })), boardRows }, null, 1));
const listOut = opt('--list');
if (listOut) {
  const out = ['# Work documents no current record names', ...docRows.filter((x) => !x.ok).map((x) => x.f),
    '', '# Commits linked to no record', ...commitRows.filter((x) => !x.ok).map((x) => `${x.h} ${x.subj}`),
    '', '# Session records not on the board', ...boardRows.filter((x) => !x.ok).map((x) => `${x.id} ${x.date}`)];
  writeFileSync(listOut, out.join('\n') + '\n');
}

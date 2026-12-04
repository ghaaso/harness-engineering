// tools/library-coverage.mjs: how much of the work done in this repository the record library holds.
// Read-only. Written 2026-12-04 for the owner's report that the library covers about 10 % of the work.
//
//   node tools/library-coverage.mjs [--since 2026-11-18] [--json out.json] [--list missing.txt] [--depth rows.tsv]
//                                   [--live 2026-11-27] [--streams 12]
//
// Three measures of breadth, each a share with its count, then depth (4) and the gaps (5):
//  1. Work documents: the documents work ends in (state files, reports, hand-backs, hypotheses, designs, plans,
//     verdicts, results), added since the library began (git, plus untracked ones on disk with a later date).
//     Recorded = a current record (not superseded) names the file: its path, its folder and name, or its name when
//     no other file in the repository has that name. The same test is what `bash library/lookup.sh <name>` does
//     (a case-insensitive search of every current record's line), so "recorded" also means "lookup finds it".
//  2. Commits since the library began (no merges): linked = the message names a record id that exists, the commit
//     adds journal lines, or a file it changed is named by a current record (journal and generic files excepted).
//  3. The board: current records of sessions whose id is on library/INDEX.md, alone or inside a run "a-0001 to a-0009"
//     / "a-0001 to 0009". Records written by readers from documents (the prefixes of library/reader-prefixes.txt) are
//     not session records and are left out.
//  4. Depth (library audit 2, M01; round 2, R7): for the named work documents, (a) the figures (a number with a unit,
//     distinct per document) that the claim or note of a record naming the document holds, against all their figures;
//     (b) second-level sections against naming records. The figure share is a proxy, not a count of conclusions: a
//     conclusion without a number is not seen, and a figure held by a record that names another document is not
//     counted. The blind sample of 2026-12-04 calibrates it (research-tree/build/library-fix/round2/lib2-r7.md). By
//     stream (the document's folder): the share over all its work documents, named or not, for the streams changed on
//     or after --live (default: seven days before today), lowest first; --depth writes one row per document.
//  5. Gaps (tools/record-gaps.mjs, audit 2 M03): commits that used "No record:", and work documents changed after the
//     newest current record that names them.
// What it cannot see: whether a record says everything a document concluded (4 is a proxy); work that left no file or
// commit.
// What a work-result document is and what "a current record names it" means are shared with the commit check
// (tools/check-record.mjs, run by tools/git-hooks/commit-msg), so the check and this measure cannot drift.
import { readFileSync, readdirSync, statSync, existsSync, writeFileSync } from 'node:fs';
import { join, basename, dirname } from 'node:path';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { OUT, isWorkResult, docRecorded, journalLines, recordIndex } from './check-record.mjs';
import { noRecordCommits, changedAfterRecord } from './record-gaps.mjs';

const argv = process.argv.slice(2);
const opt = (n, d) => { const i = argv.indexOf(n); return i >= 0 ? argv[i + 1] : d; };
const since = opt('--since', '2026-11-18');
const top = execFileSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim();
const git = (...a) => execFileSync('git', ['-c', 'core.longpaths=true', '-C', top, ...a], { encoding: 'utf8', maxBuffer: 1 << 28 });
// Records written by readers from documents: their id's prefix (the part before the last "-") matches a line of
// library/reader-prefixes.txt (the one list; lookup and the board read the same file). Missing file: none.
const readerPatterns = (() => {
  try { return readFileSync(join(top, 'library', 'reader-prefixes.txt'), 'utf8').split(/\r?\n/).map((l) => l.trim()).filter((l) => l && !l.startsWith('#')); } catch { return []; }
})();
const readerRe = readerPatterns.length ? new RegExp('^(' + readerPatterns.join('|') + ')$') : null;
const isReader = (id) => !!readerRe && readerRe.test(String(id).replace(/-[^-]*$/, ''));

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
const idx = recordIndex(lines, [...tracked, ...untracked]);
const { recs, ids, current, recorded, whoNames } = idx;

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
// is one document: counted once, recorded if any copy is named. Copies are looked for among all markdown files.
const docs = [...added.keys()].filter((f) => isWorkResult(f) && existsSync(join(top, f))).sort();
const hashOf = (f) => createHash('sha256').update(readFileSync(join(top, f))).digest('hex');
const sameName = new Map();
for (const f of tracked.concat(untracked)) { const b = basename(f).toLowerCase(); if (b.endsWith('.md')) (sameName.get(b) || sameName.set(b, []).get(b)).push(f); }
// figures: a number with a unit, distinct per text (the audit's count, docs/program/library-coverage-2026-12-04/audit-2/audit3.mjs)
const FIG = /(\d[\d.,]*\d|\d)\s?(%|percent|M\b|K\b|B\b|ms\b|GB\b|MB\b|KB\b|tokens\b|s\b|x\b|times\b|hours?\b|min(?:utes)?\b)/g;
const figs = (t) => {
  const s = new Set();
  for (const m of String(t).matchAll(FIG)) {
    const n = m[1].replace(/,(?=\d{3}\b)/g, '').replace(/[.,]$/, '');
    const u = m[2].toLowerCase().replace(/^percent$/, '%').replace(/^hours?$/, 'h').replace(/^min(utes)?$/, 'min');
    s.add(n + u);
  }
  return s;
};
const seen = new Map(); // hash -> row
const docRows = [];
for (const f of docs) {
  const h = hashOf(f);
  const copies = (sameName.get(basename(f).toLowerCase()) || []).filter((g) => g !== f && existsSync(join(top, g)) && hashOf(g) === h);
  const ok = docRecorded(f, copies, recorded);
  const namers = [f, ...copies].flatMap((g) => whoNames(g));
  if (seen.has(h)) { const row = seen.get(h); row.ok = row.ok || ok; row.copies.push(f); for (const i of namers) row.namers.add(i); continue; }
  const text = readFileSync(join(top, f), 'utf8');
  const row = { f, day: added.get(f), ok, copies: [], kb: Math.round(text.length / 102.4) / 10, sections: (text.match(/^##\s/gm) || []).length, figs: figs(text), namers: new Set(namers) };
  seen.set(h, row); docRows.push(row);
}
for (const row of docRows) {
  const held = new Set();
  for (const i of row.namers) for (const g of figs((current[i].r.claim || '') + ' ' + (current[i].r.note || ''))) if (row.figs.has(g)) held.add(g);
  row.records = row.namers.size; row.figures = row.figs.size; row.held = held.size;
  row.byReader = [...row.namers].filter((i) => isReader(current[i].r.id)).length;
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
const sessionCur = current.filter((x) => !isReader(x.r.id));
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
console.log(`Since ${since}. Records: ${recs.length}, current ${current.length}, of sessions ${sessionCur.length} (the rest read from documents).`);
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

// ---- 4. depth of the named documents, and by stream
const med = (xs) => { if (!xs.length) return 0; const t = [...xs].sort((a, b) => a - b); return t[Math.floor(t.length / 2)]; };
const sum = (rows, k) => rows.reduce((a, x) => a + x[k], 0);
const named = docRows.filter((x) => x.records);
const shares = named.filter((x) => x.figures >= 5).map((x) => x.held / x.figures);
result.depth = {
  named: named.length, kb: Math.round(sum(named, 'kb')),
  figures: sum(named, 'figures'), held: sum(named, 'held'), pct: pct(sum(named, 'held'), sum(named, 'figures')),
  medianShare: Math.round(1000 * med(shares)) / 10, docsWith5: shares.length,
  noneHeld: named.filter((x) => x.figures >= 5 && !x.held).length,
  sections: sum(named, 'sections'), records: sum(named, 'records'),
  moreSectionsThanRecords: named.filter((x) => x.sections > x.records).length,
  fiveSectionsOneRecord: named.filter((x) => x.sections >= 5 && x.records === 1).length,
  namedOnlyByReaders: named.filter((x) => x.byReader === x.records).length,
};
const D = result.depth;
console.log(`4. Depth of the ${D.named} named documents (${D.kb} KB): figures held by a naming record ${D.held} of ${D.figures} (${D.pct} %); median per document ${D.medianShare} % over the ${D.docsWith5} with 5 figures or more, ${D.noneHeld} of them with none held`);
console.log(`   second-level sections ${D.sections} against naming records ${D.records}; documents with more sections than naming records ${D.moreSectionsThanRecords}; with 5 sections or more and one record ${D.fiveSectionsOneRecord}; named only by records read from documents ${D.namedOnlyByReaders}`);
// the day each document last changed: commits since --since, then uncommitted changes and untracked files by their time on disk
const lastDay = new Map();
for (const block of git('log', `--since=${since}`, '--no-merges', '--name-only', '--date=short', '--format=%x01%ad').split('\x01').filter(Boolean)) {
  const [day, ...fs] = block.split(/\r?\n/).filter(Boolean);
  for (const f of fs) if (!lastDay.has(f)) lastDay.set(f, day);
}
for (const f of git('diff', '--name-only', '-z', 'HEAD').split('\0').filter(Boolean).concat(untracked)) {
  try { const d = new Date(statSync(join(top, f)).mtimeMs).toISOString().slice(0, 10); if (d > (lastDay.get(f) || '')) lastDay.set(f, d); } catch { /* gone */ }
}
for (const row of docRows) row.last = [row.f, ...row.copies].reduce((m, g) => ((lastDay.get(g) || '') > m ? lastDay.get(g) : m), row.day || '');
const live = opt('--live', new Date(Date.now() - 7 * 864e5).toISOString().slice(0, 10));
const streams = new Map();
for (const row of docRows) {
  const k = dirname(row.f);
  const e = streams.get(k) || { stream: k, docs: 0, named: 0, kb: 0, figures: 0, held: 0, last: '' };
  e.docs++; if (row.records) e.named++; e.kb += row.kb; e.figures += row.figures; e.held += row.held; if (row.last > e.last) e.last = row.last;
  streams.set(k, e);
}
const liveRows = [...streams.values()].filter((e) => e.last >= live && e.figures >= 20).map((e) => ({ ...e, kb: Math.round(e.kb), pct: pct(e.held, e.figures) }))
  .sort((a, b) => a.pct - b.pct || b.kb - a.kb);
result.depth.live = live; result.depth.streams = liveRows;
const nStreams = +opt('--streams', 12);
console.log(`   streams (folders) changed on or after ${live} with 20 figures or more: ${liveRows.length}; lowest depth first (figures held of all their work documents, named or not):`);
for (const e of liveRows.slice(0, nStreams)) console.log(`     ${e.pct} % ${e.held}/${e.figures}  ${e.named} of ${e.docs} named, ${e.kb} KB, last ${e.last}  ${e.stream}`);

// ---- 5. gaps (tools/record-gaps.mjs)
const names = { tracked, untracked, all: [...new Set(tracked.concat(untracked))] };
names.set = new Set(names.all);
const noRec = noRecordCommits(top, since);
const changed = changedAfterRecord(top, since, idx, names);
result.gaps = { noRecordCommits: noRec.length, changedAfterRecord: changed.length };
console.log(`5. Gaps: commits that used "No record:" ${noRec.length}; work documents changed after the newest record naming them ${changed.length}`);

const depthOut = opt('--depth');
if (depthOut) writeFileSync(depthOut, ['path\tKB\tsections\trecords\tby_readers\tfigures\theld\tlast_change', ...docRows.map((x) => [x.f, x.kb, x.sections, x.records, x.byReader, x.figures, x.held, x.last].join('\t'))].join('\n') + '\n');
const jsonOut = opt('--json');
if (jsonOut) writeFileSync(jsonOut, JSON.stringify({ ...result, docRows: docRows.map(({ figs: _f, namers: _n, ...x }) => x), commitRows: commitRows.map(({ h, day, subj, ok }) => ({ h, day, subj, ok })), boardRows }, null, 1));
const listOut = opt('--list');
if (listOut) {
  const out = ['# Work documents no current record names', ...docRows.filter((x) => !x.ok).map((x) => x.f),
    '', '# Commits linked to no record', ...commitRows.filter((x) => !x.ok).map((x) => `${x.h} ${x.subj}`),
    '', '# Session records not on the board', ...boardRows.filter((x) => !x.ok).map((x) => `${x.id} ${x.date}`),
    '', '# Named documents whose records hold none of their figures (5 figures or more)', ...named.filter((x) => x.figures >= 5 && !x.held).map((x) => `${x.f} ${x.figures} figures, ${x.records} records`),
    '', '# Commits that used "No record:"', ...noRec.map((c) => `${c.commit} ${c.day} ${c.subject}: ${c.reason}`),
    '', '# Work documents changed after the newest record naming them', ...changed.map((c) => `${c.path} changed ${c.changed}, newest record ${c.newest_record}`)];
  writeFileSync(listOut, out.join('\n') + '\n');
}
